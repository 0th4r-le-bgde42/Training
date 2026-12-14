#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    Push(i32),
    Pop,
    Add,
    Dup,
}

pub fn run(cmds: &[Command]) -> Vec<i32> {
    let mut stack = Vec::new();
    for cmd in cmds {
        match *cmd {
            Command::Push(n) => stack.push(n),
            Command::Pop => {
                stack.pop();
            }
            Command::Add => {
                if stack.len() < 2 {
                    continue;
                } else {
                    if let (Some(b), Some(a)) = (stack.pop(), stack.pop()) {
                        stack.push(a + b);
                    }
                }
            }
            Command::Dup => {
                if let Some(&top) = stack.last() {
                    stack.push(top);
                }
            }
        }
    }

    stack
}
