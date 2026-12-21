pub enum NodeState {
    Idle,
    Alert(u8),
    Locked(String),
}

pub struct GuardNode {
    pub id: String,
    pub state: NodeState,
}

pub fn describe(node: &GuardNode) -> String {
    match &node.state {
        NodeState::Idle => format!("Вузол {} неактивний.", node.id),
        NodeState::Alert(level) => format!("Вузол {} у тривозі, рівень {level}.", node.id),
        NodeState::Locked(code) => format!("Вузол {} заблокований, код {code}.", node.id),
    }
}

impl GuardNode {
    pub fn escalate(&mut self) {
        self.state = match &self.state {
            NodeState::Idle => NodeState::Alert(10),
            NodeState::Alert(level) => NodeState::Alert(level.saturating_add(20).min(100)),
            NodeState::Locked(code) => NodeState::Locked(code.clone()),
        };
    }

    pub fn lock(&mut self, code: String) {
        self.state = NodeState::Locked(code);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describe_reports_state() {
        let idle = GuardNode { id: "PX-01".into(), state: NodeState::Idle };
        assert_eq!(describe(&idle), "Вузол PX-01 неактивний.");

        let alert = GuardNode { id: "PX-02".into(), state: NodeState::Alert(42) };
        assert_eq!(describe(&alert), "Вузол PX-02 у тривозі, рівень 42.");

        let locked = GuardNode { id: "PX-03".into(), state: NodeState::Locked("L-9".into()) };
        assert_eq!(describe(&locked), "Вузол PX-03 заблокований, код L-9.");
    }

    #[test]
    fn escalate_from_start_level() {
        let mut node = GuardNode { id: "PX-01".into(), state: NodeState::Alert(25) };
        node.escalate();
        assert_eq!(describe(&node), "Вузол PX-01 у тривозі, рівень 45.");
    }

    #[test]
    fn escalate_keeps_locked() {
        let mut node = GuardNode { id: "PX-01".into(), state: NodeState::Locked("L-9".into()) };
        node.escalate();
        assert_eq!(describe(&node), "Вузол PX-01 заблокований, код L-9.");
    }
}