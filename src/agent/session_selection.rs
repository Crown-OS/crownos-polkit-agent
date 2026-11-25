#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCandidate {
    pub id: String,
    pub seat_id: String,
    pub active: bool,
}

/// The first session that is active and sits on a seat. Seatless sessions, such as SSH logins,
/// never show a desktop.
pub fn pick_seated_active_session(candidates: &[SessionCandidate]) -> Option<&str> {
    candidates
        .iter()
        .find(|candidate| candidate.active && !candidate.seat_id.is_empty())
        .map(|candidate| candidate.id.as_str())
}

#[cfg(test)]
mod tests {
    use super::{SessionCandidate, pick_seated_active_session};

    fn candidate(id: &str, seat_id: &str, active: bool) -> SessionCandidate {
        SessionCandidate {
            id: id.to_owned(),
            seat_id: seat_id.to_owned(),
            active,
        }
    }

    #[test]
    fn active_tty_wins_over_earlier_seatless_ssh_session() {
        let candidates = [candidate("1", "", true), candidate("2", "seat0", true)];
        assert_eq!(pick_seated_active_session(&candidates), Some("2"));
    }

    #[test]
    fn inactive_seated_session_is_skipped() {
        let candidates = [
            candidate("1", "seat0", false),
            candidate("2", "seat0", true),
        ];
        assert_eq!(pick_seated_active_session(&candidates), Some("2"));
    }

    #[test]
    fn first_active_session_wins_when_two_seats_are_active() {
        let candidates = [candidate("3", "seat1", true), candidate("2", "seat0", true)];
        assert_eq!(pick_seated_active_session(&candidates), Some("3"));
    }

    #[test]
    fn no_seated_active_session_gives_none() {
        let candidates = [candidate("1", "", true), candidate("2", "seat0", false)];
        assert_eq!(pick_seated_active_session(&candidates), None);
    }
}
