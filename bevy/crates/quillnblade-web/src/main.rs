use std::{
    env, fs,
    io::{self, BufRead, BufReader},
    path::Path,
    process::{Command, ExitStatus, Stdio},
};

const BROWSER_URL: &str = "http://127.0.0.1:8081/";

fn require_success(status: ExitStatus, task: &str) -> io::Result<()> {
    if status.success() {
        return Ok(());
    }
    Err(io::Error::other(format!("{task} failed ({status})")))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    env::set_current_dir(root)?;

    let mut build = Command::new("sh");
    build.arg("tools/build-web.sh").env("CARGO", env!("CARGO"));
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
