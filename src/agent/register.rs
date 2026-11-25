use std::{collections::HashMap, env};

use zbus::{Connection, proxy, zvariant::Value};

/// Where the agent object lives on the system bus.
pub const AGENT_PATH: &str = "/org/crownos/PolicyKit1/AuthenticationAgent";

const LOCALE_VARIABLES: [&str; 3] = ["LC_ALL", "LC_MESSAGES", "LANG"];

const ALREADY_REGISTERED_ERROR_NAME: &str = "org.freedesktop.PolicyKit1.Error.Failed";
const ALREADY_REGISTERED_DESCRIPTION: &str = "authentication agent already exists";

#[proxy(
    interface = "org.freedesktop.PolicyKit1.Authority",
    default_service = "org.freedesktop.PolicyKit1",
    default_path = "/org/freedesktop/PolicyKit1/Authority"
)]
trait Authority {
    fn register_authentication_agent(
        &self,
        subject: &(&str, HashMap<&str, Value<'_>>),
        locale: &str,
        object_path: &str,
    ) -> zbus::Result<()>;
}

/// Makes the object at [`AGENT_PATH`] the agent for logind session `session_id`.
pub async fn register(system: &Connection, session_id: &str) -> zbus::Result<()> {
    let subject = (
        "unix-session",
        HashMap::from([("session-id", Value::from(session_id))]),
    );
    AuthorityProxy::new(system)
        .await?
        .register_authentication_agent(&subject, &locale(), AGENT_PATH)
        .await
}

/// Tells whether polkitd refused because another agent already serves the session.
pub fn is_agent_already_registered(error: &zbus::Error) -> bool {
    match error {
        zbus::Error::MethodError(name, Some(description), _) => {
            is_already_registered_reply(name.as_str(), description)
        }
        _ => false,
    }
}

fn is_already_registered_reply(error_name: &str, description: &str) -> bool {
    error_name == ALREADY_REGISTERED_ERROR_NAME
        && description.contains(ALREADY_REGISTERED_DESCRIPTION)
}

fn locale() -> String {
    LOCALE_VARIABLES
        .into_iter()
        .find_map(|name| env::var(name).ok().filter(|value| !value.is_empty()))
        .unwrap_or_else(|| "C".to_owned())
}

#[cfg(test)]
mod tests {
    use super::is_already_registered_reply;

    const FAILED: &str = "org.freedesktop.PolicyKit1.Error.Failed";
    const ALREADY_EXISTS: &str = "An authentication agent already exists for the given subject";

    #[test]
    fn existing_agent_reply_is_recognized() {
        assert!(is_already_registered_reply(FAILED, ALREADY_EXISTS));
    }

    #[test]
    fn other_failures_are_not_recognized() {
        assert!(!is_already_registered_reply(FAILED, "Session not found"));
        assert!(!is_already_registered_reply(
            "org.freedesktop.PolicyKit1.Error.NotAuthorized",
            ALREADY_EXISTS
        ));
    }
}
