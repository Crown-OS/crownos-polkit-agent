use std::process;

use nix::unistd::getuid;
use thiserror::Error;
use zbus::{Connection, proxy::CacheProperties};

use super::logind::{LoginManagerProxy, LoginSessionProxy, LoginUserProxy};

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("asking logind for the session failed: {0}")]
    Logind(#[from] zbus::Error),
    #[error("the user has no graphical session")]
    NoGraphicalSession,
}

/// The logind session that polkit gives this process: the session of the process, else the
/// user's display session. A systemd user service belongs to no session. polkit refuses an
/// agent that registers for a different session ("Passed session and the session the caller is
/// in differs"), so the agent uses the same rule as polkit.
pub async fn current_session_id(system: &Connection) -> Result<String, SessionError> {
    let manager = LoginManagerProxy::new(system).await?;
    if let Ok(path) = manager.get_session_by_pid(process::id()).await {
        let session = LoginSessionProxy::builder(system)
            .path(path)?
            .cache_properties(CacheProperties::No)
            .build()
            .await?;
        return Ok(session.id().await?);
    }
    let user = LoginUserProxy::builder(system)
        .path(manager.get_user(getuid().as_raw()).await?)?
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    let (id, _) = user.display().await?;
    if id.is_empty() {
        return Err(SessionError::NoGraphicalSession);
    }
    Ok(id)
}
