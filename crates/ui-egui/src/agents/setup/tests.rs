//! The setup command and JSON of each kind of install, and the quoting of the paths in them.

use std::ffi::OsString;
use std::path::Path;

use serde_json::{Value, json};

use super::{AgentSetup, SetupProblem, Shell};

/// The setup of the app `exe` with the environment `vars`, its command-line tool beside it.
fn setup(exe: &str, vars: &[(&str, &str)]) -> Result<AgentSetup, SetupProblem> {
    AgentSetup::of(Path::new(exe), |key| vars.iter().find(|(name, _)| *name == key).map(|(_, value)| OsString::from(value)), |_| true)
}

/// A setup that runs `program mcp`.
fn running(program: &str) -> AgentSetup {
    AgentSetup { program: program.into(), args: vec!["mcp".into()], config_dir: None }
}

/// The server entry of `setup`'s JSON.
fn server(setup: &AgentSetup) -> Value {
    let whole: Value = serde_json::from_str(&setup.json()).unwrap();
    whole["mcpServers"]["vectorz"].clone()
}

#[test]
fn the_tool_beside_the_app_is_run_by_its_whole_path() {
    let found = setup("/Applications/VectorZ.app/Contents/MacOS/VectorZ", &[]).unwrap();
    let cli = Path::new("/Applications/VectorZ.app/Contents/MacOS").join(format!("vectorz-cli{}", std::env::consts::EXE_SUFFIX));
    assert_eq!(server(&found), json!({"command": cli.to_str().unwrap(), "args": ["mcp"]}));
}

#[test]
fn a_path_with_spaces_or_quotes_is_one_word_of_the_command() {
    let command = |program: &str, shell| running(program).command_for(shell);
    for (program, shell, quoted) in [
        ("/usr/bin/vectorz-cli", Shell::Posix, "/usr/bin/vectorz-cli"),
        ("/My Apps/vectorz-cli", Shell::Posix, "'/My Apps/vectorz-cli'"),
        ("/Ann's $HOME/vectorz-cli", Shell::Posix, r"'/Ann'\''s $HOME/vectorz-cli'"),
        (r"C:\Apps\vectorz-cli.exe", Shell::Windows, r"C:\Apps\vectorz-cli.exe"),
        (r"C:\Program Files\vectorz-cli.exe", Shell::Windows, r#""C:\Program Files\vectorz-cli.exe""#),
        (r"C:\Ann's\vectorz-cli.exe", Shell::Windows, r#""C:\Ann's\vectorz-cli.exe""#),
        (r"C:\Ann's $1\vectorz-cli.exe", Shell::Windows, r"'C:\Ann''s $1\vectorz-cli.exe'"),
    ] {
        assert_eq!(command(program, shell), format!("claude mcp add --scope user vectorz -- {quoted} mcp"));
    }
}

#[test]
fn a_flatpak_and_an_appimage_run_the_tool_through_the_package() {
    let flatpak = [("FLATPAK_ID", "com.pintaz.vectorz")];
    let found = setup("/app/bin/vectorz", &flatpak).unwrap();
    assert_eq!(
        found.command_for(Shell::Posix),
        "claude mcp add --scope user vectorz -- flatpak run --command=vectorz-cli com.pintaz.vectorz mcp"
    );
    let image = [("APPIMAGE", "/home/ann/VectorZ.AppImage"), ("APPDIR", "/tmp/.mount_Vector")];
    assert!(!found.in_app_image());
    let found = setup("/tmp/.mount_Vector/usr/bin/vectorz", &image).unwrap();
    assert!(found.in_app_image());
    assert_eq!(server(&found), json!({"command": "/home/ann/VectorZ.AppImage", "args": ["--cli", "mcp"]}));
}

/// A program inherits the variables of the Flatpak or AppImage that started it, such as a terminal's.
#[test]
fn another_packages_variables_do_not_change_the_tool() {
    let plain = setup("/usr/bin/vectorz", &[]).unwrap();
    let inherited = [("FLATPAK_ID", "org.example.Terminal"), ("APPIMAGE", "/home/ann/Terminal.AppImage"), ("APPDIR", "/tmp/.mount_Term")];
    assert_eq!(setup("/usr/bin/vectorz", &inherited), Ok(plain));
}

/// The tool finds the open window through the settings folder, so it is given the one the window was started with.
#[cfg(unix)]
#[test]
fn the_settings_folder_the_window_was_started_with_is_passed_on() {
    let folder = ("VECTORZ_CONFIG_DIR", "/work/my settings");
    let found = setup("/usr/bin/vectorz", &[folder]).unwrap();
    assert_eq!(
        found.command_for(Shell::Posix),
        "claude mcp add -e 'VECTORZ_CONFIG_DIR=/work/my settings' --scope user vectorz -- /usr/bin/vectorz-cli mcp"
    );
    assert_eq!(server(&found)["env"], json!({"VECTORZ_CONFIG_DIR": "/work/my settings"}));

    let found = setup("/app/bin/vectorz", &[folder, ("FLATPAK_ID", "com.pintaz.vectorz")]).unwrap();
    let args = ["run", "--command=vectorz-cli", "--env=VECTORZ_CONFIG_DIR=/work/my settings", "com.pintaz.vectorz", "mcp"];
    assert_eq!(server(&found), json!({"command": "flatpak", "args": args}));

    let empty = setup("/usr/bin/vectorz", &[("VECTORZ_CONFIG_DIR", "")]).unwrap();
    assert_eq!(server(&empty).get("env"), None);
}

#[test]
fn an_install_without_a_lasting_tool_has_no_command() {
    // A Flatpak built without the tool has none either.
    for exe in ["/opt/vectorz", "/app/bin/vectorz"] {
        let missing = AgentSetup::of(Path::new(exe), |key| (key == "FLATPAK_ID").then(|| "com.pintaz.vectorz".into()), |_| false);
        assert_eq!(missing, Err(SetupProblem::NoCli), "{exe}");
    }
    let moved = setup("/private/var/folders/x/T/AppTranslocation/1/d/VectorZ.app/Contents/MacOS/VectorZ", &[]);
    assert_eq!(moved, Err(SetupProblem::TemporaryCopy));
}

/// The release's disk image has a link to Applications beside the app. An app at the top of another disk has none.
#[cfg(unix)]
#[test]
fn an_app_on_its_disk_image_has_no_command() {
    let volume = tempfile::tempdir().unwrap();
    let exe = volume.path().join("VectorZ.app/Contents/MacOS/VectorZ");
    let found = || AgentSetup::of(&exe, |_| None, |_| true);
    assert!(found().is_ok());
    std::os::unix::fs::symlink("/Applications", volume.path().join("Applications")).unwrap();
    assert_eq!(found(), Err(SetupProblem::TemporaryCopy));
}

/// A link to the app, or to the folder an AppImage is mounted in, leads to the same install.
#[cfg(unix)]
#[test]
fn links_lead_to_the_install() {
    let dir = tempfile::tempdir().unwrap();
    // The temporary folder can itself be behind a link (macOS).
    let base = dir.path().canonicalize().unwrap();
    let install = base.join("install");
    std::fs::create_dir(&install).unwrap();
    let (exe, cli) = (install.join("vectorz"), install.join("vectorz-cli"));
    std::fs::write(&exe, "").unwrap();
    std::fs::write(&cli, "").unwrap();
    let link = base.join("started");
    std::os::unix::fs::symlink(&exe, &link).unwrap();
    let found = AgentSetup::of(&link, |_| None, Path::is_file).unwrap();
    assert_eq!(server(&found)["command"], json!(cli));

    let mount = base.join("mount");
    std::os::unix::fs::symlink(&install, &mount).unwrap();
    let env = |key: &str| match key {
        "APPIMAGE" => Some(OsString::from("/home/ann/VectorZ.AppImage")),
        "APPDIR" => Some(mount.clone().into_os_string()),
        _ => None,
    };
    let found = AgentSetup::of(&exe, env, Path::is_file).unwrap();
    assert_eq!(server(&found)["command"], "/home/ann/VectorZ.AppImage");
}

/// A client registered while agents can't reach the window would work outside the agent folders, so there is a command
/// only while they can.
#[test]
fn the_command_is_given_only_while_agents_reach_the_window() {
    use crate::agents::Agents;
    use craft::automation::agents::{AgentSettings, AgentSwitch};
    let agents = |switch: AgentSwitch, consent: bool, control: bool| {
        let mut settings = AgentSettings::default();
        settings.allow_agent_control = control;
        Agents::new(None, "VectorZ test".into(), switch, settings, Box::new(|_, _| Ok(())))
            .with_default_folder(None)
            .with_connect_agents(consent)
            .with_setup(Ok(running("/usr/bin/vectorz-cli")))
    };
    let given = Ok(running("/usr/bin/vectorz-cli"));
    let own = || AgentSwitch::fixed(false, false);
    assert_eq!(agents(own(), true, true).setup(), given);
    assert_eq!(agents(own(), false, true).setup(), Err(SetupProblem::AgentsOff));
    assert_eq!(agents(own(), true, false).setup(), Err(SetupProblem::AgentsOff));
    // With the suite's flag the launcher's switch decides instead of the window's own consent.
    assert_eq!(agents(AgentSwitch::fixed(true, true), false, true).setup(), given);
    assert_eq!(agents(AgentSwitch::fixed(true, false), true, true).setup(), Err(SetupProblem::LauncherOff));
    assert_eq!(agents(AgentSwitch::fixed(true, true), true, false).setup(), Err(SetupProblem::ControlOff));
    assert_eq!(agents(own(), true, true).launched_with_control(Some(7979)).setup(), Err(SetupProblem::StartedWithControl));
}

#[cfg(target_os = "linux")]
#[test]
fn a_path_that_is_not_text_has_no_command() {
    use std::os::unix::ffi::OsStrExt as _;
    let exe = Path::new(std::ffi::OsStr::from_bytes(b"/opt/\xff/vectorz"));
    assert_eq!(AgentSetup::of(exe, |_| None, |_| true), Err(SetupProblem::NotText));
}
