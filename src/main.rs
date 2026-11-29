
use std::{
    env,
    fs,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

use std::os::windows::process::CommandExt;

const CREATE_NEW_CONSOLE: u32 = 0x00000010;
const CREATE_NO_WINDOW: u32 = 0x08000000;

const APP_NAME: &str = "SOKHO-Phantom";
const REG_KEY: &str = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";

fn install_dir() -> PathBuf {
    PathBuf::from(env::var("LOCALAPPDATA").unwrap())
        .join(APP_NAME)
}

fn show_terminal() {
    let script = r#"
$Host.UI.RawUI.WindowTitle = 'SOKHO PHANTOM v2.0'
$Host.UI.RawUI.BackgroundColor = 'Black'
$Host.UI.RawUI.ForegroundColor = 'Green'
Clear-Host

function Type-Text($message) {
    foreach ($char in $message.ToCharArray()) {
        Write-Host -NoNewline $char -ForegroundColor Green
        Start-Sleep -Milliseconds (Get-Random -Minimum 15 -Maximum 55)
    }
    Write-Host ''
}

$messages = @(
    '[+] SOKHO PHANTOM INITIALIZED',
    '[+] Loading virtual modules...',
    '[+] Scanning local environment...',
    '[+] Analyzing network packets...',
    '[+] Establishing virtual connection...',
    '[+] Decrypting simulated data...',
    '[!] SECURITY OVERRIDE SIMULATION',
    '[+] Access granted...',
    '[+] System integrity: OK',
    '[+] No actual system changes made.',
    '',
    '[*] PHANTOM PROTOCOL ACTIVE'
)

foreach ($message in $messages) {
    Type-Text $message
    Start-Sleep -Milliseconds 350
}

Write-Host ''
Write-Host '[*] Closing in 30 seconds...' -ForegroundColor DarkGreen
Start-Sleep -Seconds 30
"#;

    let _ = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .creation_flags(CREATE_NEW_CONSOLE)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn startup_script(directory: &PathBuf, exe: &PathBuf) -> PathBuf {
    let vbs = directory.join("startup.vbs");

    let escaped = exe.to_string_lossy()
        .replace("\"", "\"\"");

    let content = format!(
        "Set shell = CreateObject(\"WScript.Shell\")\nshell.Run \"\"\"{}\"\" --background\", 0, False\n",
        escaped
    );

    fs::write(&vbs, content).expect("Cannot create startup launcher");
    vbs
}

fn install() {
    let source = env::current_exe().unwrap();
    let directory = install_dir();

    fs::create_dir_all(&directory).unwrap();

    let destination = directory.join("SOKHO-Phantom.exe");

    if source != destination {
        fs::copy(&source, &destination).unwrap();
    }

    let vbs = startup_script(&directory, &destination);

    let startup_command = format!(
        "wscript.exe \"{}\"",
        vbs.display()
    );

    let status = Command::new("reg.exe")
        .args([
            "add",
            REG_KEY,
            "/v",
            "SOKHOPhantom",
            "/t",
            "REG_SZ",
            "/d",
            &startup_command,
            "/f",
        ])
        .status()
        .expect("Cannot access Windows Registry");

    if status.success() {
        println!("SOKHO Phantom installed successfully!");
        println!("Startup has been configured.");
    } else {
        println!("Startup registration failed.");
    }
}

fn uninstall() {
    let _ = Command::new("reg.exe")
        .args([
            "delete",
            REG_KEY,
            "/v",
            "SOKHOPhantom",
            "/f",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    let directory = install_dir();

    let cleanup = format!(
        "timeout /t 2 /nobreak >nul & rmdir /s /q \"{}\"",
        directory.display()
    );

    let _ = Command::new("cmd.exe")
        .args(["/C", &cleanup])
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    println!("SOKHO Phantom uninstall requested.");
}

fn background() {
    loop {
        show_terminal();
        thread::sleep(Duration::from_secs(900));
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(String::as_str) {
        Some("--install") => install(),
        Some("--uninstall") => uninstall(),
        Some("--run") => show_terminal(),
        Some("--background") => background(),

        _ => {
            println!("SOKHO PHANTOM v2.0");
            println!("Commands:");
            println!("  --install");
            println!("  --uninstall");
            println!("  --run");
            println!("  --background");
        }
    }
}
