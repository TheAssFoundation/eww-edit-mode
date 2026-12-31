use std::process::Command;

pub mod build_widget;
pub mod circular_progressbar;
pub mod def_widget_macro;
pub mod graph;
mod systray;
pub mod transform;
pub mod widget_definitions;
pub mod window;

/// Run a command that was provided as an attribute.
/// This command may use placeholders which will be replaced by the values of the arguments given.
/// This can either be the placeholder `{}`, which will be replaced by the first argument,
/// Or a placeholder like `{0}`, `{1}`, etc, which will refer to the respective argument.
///
/// Placeholders are replaced in the text of the command, so the shell reads the value as code. The arguments are therefore
/// also given to the shell as `$1`, `$2`, etc: `"$1"` is always exactly the value, whatever quotes or semicolons it holds.
fn run_command<T>(timeout: std::time::Duration, cmd: &str, args: &[T])
where
    T: 'static + std::fmt::Display + Send + Sync + Clone,
{
    use wait_timeout::ChildExt;
    let cmd = replace_placeholders(cmd, args);
    let shell_args = shell_arguments(args);
    std::thread::Builder::new()
        .name("command-execution-thread".to_string())
        .spawn(move || {
            log::debug!("Running command from widget [timeout: {}ms]: {}", timeout.as_millis(), cmd);
            let child = Command::new("/bin/sh").arg("-c").arg(&cmd).arg("eww").args(&shell_args).spawn();
            match child {
                Ok(mut child) => match child.wait_timeout(timeout) {
                    // child timed out
                    Ok(None) => {
                        log::error!("WARNING: command {} timed out", &cmd);
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                    Err(err) => log::error!("Failed to execute command {}: {}", cmd, err),
                    Ok(Some(_)) => {}
                },
                Err(err) => log::error!("Failed to launch child process: {}", err),
            }
        })
        .expect("Failed to start command-execution-thread");
}

/// The arguments of a command as the shell gets them. A process argument cannot hold a NUL, and one that is too long would
/// keep the command from starting at all (Linux takes 128 KiB).
fn shell_arguments<T: std::fmt::Display>(args: &[T]) -> Vec<String> {
    args.iter()
        .map(|arg| arg.to_string())
        .map(|arg| if arg.contains('\0') || arg.len() > 100_000 { String::new() } else { arg })
        .collect()
}

fn replace_placeholders<T>(cmd: &str, args: &[T]) -> String
where
    T: 'static + std::fmt::Display + Send + Sync + Clone,
{
    if !args.is_empty() {
        let cmd = cmd.replace("{}", &format!("{}", args[0]));
        args.iter().enumerate().fold(cmd, |acc, (i, arg)| acc.replace(&format!("{{{}}}", i), &format!("{}", arg)))
    } else {
        cmd.to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_shell_arguments() {
        let value = "file:///tmp/a';echo oops;'";
        let output = Command::new("/bin/sh")
            .arg("-c")
            .arg("printf %s \"$1\"")
            .arg("eww")
            .args(shell_arguments(&[value]))
            .output()
            .unwrap();
        assert_eq!(value, String::from_utf8(output.stdout).unwrap());
        assert_eq!(vec!["", ""], shell_arguments(&["a\0b".to_string(), "x".repeat(200_000)]));
    }

    #[test]
    fn test_replace_placeholders() {
        assert_eq!("foo", replace_placeholders("foo", &[""]),);
        assert_eq!("foo hi", replace_placeholders("foo {}", &["hi"]),);
        assert_eq!("foo hi", replace_placeholders("foo {}", &["hi", "ho"]),);
        assert_eq!("bar foo baz", replace_placeholders("{0} foo {1}", &["bar", "baz"]),);
        assert_eq!("baz foo bar", replace_placeholders("{1} foo {0}", &["bar", "baz"]),);
    }
}
