use sidkit::guard::{describe, GuardNode, NodeState};

fn main() {
    let mut node = GuardNode { id: "PX-01".into(), state: NodeState::Alert(25) };
    node.escalate();
    println!("{}", describe(&node));
}