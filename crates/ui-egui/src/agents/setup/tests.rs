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

/// Each kind of install gets the two folders `mcp` needs, after the tool's own arguments, and a Flatpak also the options
/// that let it see them.
#[test]
fn the_setup_names_the_agent_folders() {
    let words = |setup: AgentSetup, read: &str, write: &str| server(&setup.with_folders(Path::new(read), Path::new(write)).unwrap())["args"].take();
    let roots = ["--automation-read-root", "/work/my files", "--automation-write-root", "/work/out"];
    assert_eq!(words(running("/usr/bin/vectorz-cli"), roots[1], roots[3]), json!([&["mcp"][..], &roots].concat()));
    let folder = r"\\?\C:\Documents\project.";
    assert_eq!(
        words(running("/usr/bin/vectorz-cli"), folder, roots[3]),
        json!(["mcp", "--automation-read-root", folder, "--automation-write-root", roots[3]])
    );

    let image = [("APPIMAGE", "/home/ann/VectorZ.AppImage"), ("APPDIR", "/tmp/.mount_Vector")];
    let found = setup("/tmp/.mount_Vector/usr/bin/vectorz", &image).unwrap();
    assert_eq!(words(found, roots[1], roots[3]), json!([&["--cli", "mcp"][..], &roots].concat()));

    let flatpak = || setup("/app/bin/vectorz", &[("FLATPAK_ID", "com.pintaz.vectorz")]).unwrap();
    let tool = ["--command=vectorz-cli", "com.pintaz.vectorz", "mcp"];
    let seen = ["run", "--filesystem=/work/my files:create", "--filesystem=/work/out:create"];
    assert_eq!(words(flatpak(), roots[1], roots[3]), json!([&seen[..], &tool, &roots].concat()));
    // One folder for both is named once, and one chosen in a file dialog is there in every run.
    let same = |folder: &'static str| ["--automation-read-root", folder, "--automation-write-root", folder];
    assert_eq!(
        words(flatpak(), "/work/a:b", "/work/a:b"),
        json!([&["run", r"--filesystem=/work/a\:b:create"][..], &tool, &same("/work/a:b")].concat())
    );
    let chosen = "/run/user/1000/doc/1a2b/out";
    assert_eq!(words(flatpak(), chosen, chosen), json!([&["run"][..], &tool, &same(chosen)].concat()));
}

/// The setup follows the saved agent folders, and there is none while one can't be opened.
#[test]
fn the_setup_follows_the_saved_folders() {
    use crate::agents::Agents;
    use craft::automation::agents::{AgentSettings, AgentSwitch};
    let dir = tempfile::tempdir().unwrap();
    let base = vectorz_engine::cmd::findfiles::real_path(dir.path()).unwrap();
    let folder = |name: &str| {
        let folder = base.join(name);
        std::fs::create_dir(&folder).unwrap();
        folder.to_str().unwrap().to_owned()
    };
    let (read, write, other) = (folder("in"), folder("out"), folder("other"));
    let mut settings = AgentSettings::default();
    (settings.read_root, settings.write_root) = (read.clone(), write.clone());
    let mut agents = Agents::new(None, "VectorZ test".into(), AgentSwitch::fixed(false, false), settings.clone(), Box::new(|_, _| Ok(())))
        .with_default_folder(None)
        .with_connect_agents(true)
        .with_setup(Ok(running("/usr/bin/vectorz-cli")));
    let named = |read: &str, write: &str| running("/usr/bin/vectorz-cli").with_folders(Path::new(read), Path::new(write));
    assert_eq!(agents.setup(), named(&read, &write));
    settings.write_root = other.clone();
    agents.set(settings.clone(), true).unwrap();
    assert_eq!(agents.setup(), named(&read, &other));
    // A copy looks at the folders again.
    std::fs::remove_dir(base.join("other")).unwrap();
    assert_eq!(agents.checked_setup(), Err(SetupProblem::NoFolders));
    std::fs::create_dir(base.join("other")).unwrap();
    assert_eq!(agents.checked_setup(), named(&read, &other));
    settings.read_root = base.join("missing").to_str().unwrap().to_owned();
    agents.set(settings.clone(), true).unwrap();
    assert_eq!(agents.setup(), Err(SetupProblem::NoFolders));
    // In a Flatpak the command shows the tool a folder that the window can't see.
    let in_flatpak = || setup("/app/bin/vectorz", &[("FLATPAK_ID", "com.pintaz.vectorz")]).unwrap();
    let mut agents = agents.with_setup(Ok(in_flatpak()));
    assert_eq!(agents.setup(), in_flatpak().with_folders(Path::new(&settings.read_root), Path::new(&settings.write_root)));
}

#[test]
fn the_flatpak_setup_leaves_default_folder_creation_to_the_tool() {
    use crate::agents::Agents;
    use craft::automation::agents::{AgentSettings, AgentSwitch};
    let dir = tempfile::tempdir().unwrap();
    let default = dir.path().join("agent-files");
    let flatpak = || setup("/app/bin/vectorz", &[("FLATPAK_ID", "com.pintaz.vectorz")]).unwrap();
    let mut agents =
        Agents::new(None, "VectorZ test".into(), AgentSwitch::fixed(false, false), AgentSettings::default(), Box::new(|_, _| Ok(())))
            .with_default_folder(Some(default.clone()))
            .with_connect_agents(true)
            .with_setup(Ok(flatpak()));
    assert_eq!(agents.setup(), flatpak().with_folders(&default, &default));
    assert!(!default.exists());
    // The page keeps the folders it looked up, and a copy looks again: a file in the folder's place can't be opened.
    std::fs::write(&default, "").unwrap();
    assert_eq!(agents.setup(), flatpak().with_folders(&default, &default));
    assert_eq!(agents.checked_setup(), Err(SetupProblem::NoFolders));
}

/// Flatpak refuses `..`, so the option and the tool's argument both name the folder it leads to, and one folder written
/// in two ways is granted once.
#[cfg(unix)]
#[test]
fn the_flatpak_setup_follows_links_and_parent_folders() {
    use crate::agents::Agents;
    use craft::automation::agents::{AgentSettings, AgentSwitch};
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    std::fs::create_dir_all(base.join("far/sub")).unwrap();
    std::fs::create_dir(base.join("far/in")).unwrap();
    std::fs::create_dir(base.join("in")).unwrap();
    std::os::unix::fs::symlink(base.join("far/sub"), base.join("link")).unwrap();
    let flatpak = || setup("/app/bin/vectorz", &[("FLATPAK_ID", "com.pintaz.vectorz")]).unwrap();
    let found = |read: &str, write: &str| {
        let mut settings = AgentSettings::default();
        settings.read_root = base.join(read).to_str().unwrap().to_owned();
        settings.write_root = base.join(write).to_str().unwrap().to_owned();
        Agents::new(None, "VectorZ test".into(), AgentSwitch::fixed(false, false), settings, Box::new(|_, _| Ok(())))
            .with_default_folder(None)
            .with_connect_agents(true)
            .with_setup(Ok(flatpak()))
            .setup()
    };
    let folder = base.join("far/in");
    assert_eq!(found("link/../in", "far/in"), flatpak().with_folders(&folder, &folder));
    assert_eq!(found("missing/../in", "far/in"), Err(SetupProblem::NoFolders));
    assert_eq!(found("far/in", "/"), Err(SetupProblem::NoFolders));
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
    let base = vectorz_engine::cmd::findfiles::real_path(dir.path()).unwrap();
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

/// A client registered while agents can't reach the window would work without one, so there is a command only while they
/// can.
#[test]
fn the_command_is_given_only_while_agents_reach_the_window() {
    use crate::agents::Agents;
    use craft::automation::agents::{AgentSettings, AgentSwitch};
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().canonicalize().unwrap();
    let agents = |switch: AgentSwitch, consent: bool, control: bool| {
        let mut settings = AgentSettings::default();
        settings.allow_agent_control = control;
        Agents::new(None, "VectorZ test".into(), switch, settings, Box::new(|_, _| Ok(())))
            .with_default_folder(Some(folder.clone()))
            .with_connect_agents(consent)
            .with_setup(Ok(running("/usr/bin/vectorz-cli")))
    };
    let given = running("/usr/bin/vectorz-cli").with_folders(&folder, &folder);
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
