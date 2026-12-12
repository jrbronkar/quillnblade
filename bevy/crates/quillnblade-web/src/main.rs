use std::{
    env, fs,
    io::{self, BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
};

const BROWSER_URL: &str = "http://127.0.0.1:8081/";

fn require_success(status: ExitStatus, task: &str) -> io::Result<()> {
    if status.success() {
        return Ok(());
    }
    Err(io::Error::other(format!("{task} failed ({status})")))
}

/// Resolve the active `bevy/` checkout root from the runtime working directory,
/// falling back to the compile-time manifest location when invoked outside a checkout.
fn resolve_bevy_root(start: &Path, fallback: &Path) -> PathBuf {
    for dir in start.ancestors() {
        if dir.join("tools/build-web.sh").is_file() {
            return dir.to_path_buf();
        }
        let nested = dir.join("bevy");
        if nested.join("tools/build-web.sh").is_file() {
            return nested;
        }
    }
    fallback.to_path_buf()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fallback = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = env::current_dir()
        .map(|cwd| resolve_bevy_root(&cwd, &fallback))
        .unwrap_or(fallback);
    env::set_current_dir(&root)?;

    let mut build = Command::new("sh");
    let cargo = env::var_os("CARGO").unwrap_or_else(|| env!("CARGO").into());
    build.arg("tools/build-web.sh").env("CARGO", cargo);
    let local_bindgen = Path::new("target/wasm-cli/wasm-bindgen");
    if env::var_os("WASM_BINDGEN").is_none() && local_bindgen.is_file() {
        build.env("WASM_BINDGEN", local_bindgen);
    }
    require_success(build.status()?, "Wasm build")?;

    let home = env::home_dir().ok_or_else(|| io::Error::other("Home directory unavailable"))?;
    let state = home.join(".quillnblade-web-dev/players.json");
    fs::create_dir_all(state.parent().unwrap())?;

    let head = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()?;
    require_success(head.status, "Reading the Git revision")?;
    let commit = std::str::from_utf8(&head.stdout)?.trim();

    let mut relay = Command::new("python3")
        .args([
            "-B",
            "tools/live_server.py",
            "--port",
            "4778",
            "--web-port",
            "8081",
            "--web",
            "target/web",
            "--assets",
            "assets",
            "--commit",
            commit,
            "--config",
            "live/config.json",
            "--state",
        ])
        .arg(state)
        .stdout(Stdio::piped())
        .spawn()?;

    let mut output = BufReader::new(relay.stdout.take().unwrap());
    let mut ready = String::new();
    output.read_line(&mut ready)?;
    if ready.starts_with("Browser listening on ") {
        println!("Open {BROWSER_URL} (Ctrl-C to stop)");
        let opener = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        if !Command::new(opener)
            .arg(BROWSER_URL)
            .status()
            .is_ok_and(|status| status.success())
        {
            eprintln!("Could not open the browser automatically. Visit {BROWSER_URL}.");
        }
    }

    print!("{ready}");
    io::copy(&mut output, &mut io::stdout())?;
    require_success(relay.wait()?, "Browser relay")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!("qnb-web-{label}-{}-{stamp}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn resolves_bevy_root_from_cwd_before_fallback() {
        let root = temp_dir("cwd");
        let repo = root.join("checkout");
        let bevy = repo.join("bevy");
        let crate_dir = bevy.join("crates/quillnblade-web");
        fs::create_dir_all(bevy.join("tools")).unwrap();
        fs::create_dir_all(&crate_dir).unwrap();
        fs::write(bevy.join("tools/build-web.sh"), "#!/bin/sh\n").unwrap();

        let fallback = root.join("stale/bevy");

        assert_eq!(resolve_bevy_root(&bevy, &fallback), bevy);
        assert_eq!(resolve_bevy_root(&crate_dir, &fallback), bevy);
        assert_eq!(resolve_bevy_root(&repo, &fallback), bevy);

        let outside = temp_dir("outside");
        assert_eq!(resolve_bevy_root(&outside, &fallback), fallback);

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
    }
}
