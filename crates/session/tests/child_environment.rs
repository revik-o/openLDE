use std::collections::{BTreeMap, BTreeSet};
use std::env::vars_os;
use std::ffi::{OsStr, OsString};
use std::iter::once;
use std::process::Command;

use openlde_configuration::BackendChoice;
use openlde_session::{DisplayEnvironment, ResolvedBackend, SessionEnvironment};

const SOCKET_NAME: &str = "wayland-openlde-environment-test";
const PUBLISHER: &str = "dbus-update-activation-environment";
const SESSION_VARIABLE_NAMES: [&str; 4] = [
    "WAYLAND_DISPLAY",
    "XDG_CURRENT_DESKTOP",
    "XDG_SESSION_TYPE",
    "XDG_SESSION_DESKTOP",
];
const PRINT_SCRIPT: &str = "printf 'WAYLAND_DISPLAY=%s\\nXDG_CURRENT_DESKTOP=%s\\nXDG_SESSION_TYPE=%s\\nXDG_SESSION_DESKTOP=%s\\n' \"$WAYLAND_DISPLAY\" \"$XDG_CURRENT_DESKTOP\" \"$XDG_SESSION_TYPE\" \"$XDG_SESSION_DESKTOP\"";

fn session_environment(choice: BackendChoice) -> SessionEnvironment {
    let backend = ResolvedBackend::choose(choice, &DisplayEnvironment::from_process());
    SessionEnvironment::builder()
        .wayland_display(SOCKET_NAME)
        .backend(backend)
        .build()
}

fn process_environment() -> BTreeMap<OsString, OsString> {
    vars_os().collect()
}

fn text(value: &OsStr) -> String {
    value.to_string_lossy().into_owned()
}

fn plan_command_line(plan: Option<&Command>) -> Vec<String> {
    plan.map(|command| {
        once(command.get_program())
            .chain(command.get_args())
            .map(text)
            .collect()
    })
    .unwrap_or_default()
}

fn plan_variable(plan: Option<&Command>, variable_name: &str) -> Option<String> {
    plan.and_then(|command| {
        command
            .get_envs()
            .find(|(name, _)| *name == variable_name)
            .and_then(|(_, value)| value.map(text))
    })
}

#[test]
fn spawned_process_sees_wayland_display() {
    let environment_before = process_environment();
    let environment = session_environment(BackendChoice::Nested);

    let output = environment
        .command("sh")
        .args(["-c", PRINT_SCRIPT])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "sh started through SessionEnvironment::command must succeed, got {:?}",
        output.status
    );
    let expected = format!(
        "WAYLAND_DISPLAY={SOCKET_NAME}\nXDG_CURRENT_DESKTOP=openLDE\nXDG_SESSION_TYPE=wayland\nXDG_SESSION_DESKTOP=openlde\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        expected,
        "a process started through SessionEnvironment::command must see the session's four variables"
    );
    assert_eq!(
        process_environment(),
        environment_before,
        "SessionEnvironment::command must leave the test process's own environment unchanged"
    );
}

#[test]
fn nested_session_does_not_publish() {
    let nested = session_environment(BackendChoice::Nested);
    let headless = session_environment(BackendChoice::Headless);
    assert!(
        nested.publication().is_none(),
        "a nested session must plan no publication, so the host's session is left alone"
    );
    assert!(
        headless.publication().is_none(),
        "a headless session must plan no publication"
    );
    assert!(
        nested.publish().is_none(),
        "publish in a nested session must start nothing"
    );

    let plan = session_environment(BackendChoice::Drm).publication();
    let command_line = plan_command_line(plan.as_ref());
    assert_eq!(
        command_line
            .iter()
            .take(2)
            .map(String::as_str)
            .collect::<Vec<_>>(),
        [PUBLISHER, "--systemd"],
        "a DRM session must plan {PUBLISHER} --systemd, got {command_line:?}"
    );
    let names: BTreeSet<&str> = command_line.iter().skip(2).map(String::as_str).collect();
    assert_eq!(
        names,
        BTreeSet::from(SESSION_VARIABLE_NAMES),
        "the publication must name the four session variables, got {command_line:?}"
    );
    assert_eq!(
        plan_variable(plan.as_ref(), "WAYLAND_DISPLAY").as_deref(),
        Some(SOCKET_NAME),
        "the publishing command must carry the session's WAYLAND_DISPLAY"
    );
}

#[test]
fn drm_session_plans_to_withdraw_what_it_published() {
    let drm = session_environment(BackendChoice::Drm);
    let publication = drm.publication();
    let published: BTreeSet<String> = plan_command_line(publication.as_ref())
        .into_iter()
        .skip(2)
        .collect();

    let withdrawal = drm.withdrawal();
    let command_line = plan_command_line(withdrawal.as_ref());
    assert_eq!(
        command_line
            .iter()
            .take(3)
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["systemctl", "--user", "unset-environment"],
        "a DRM session must plan systemctl --user unset-environment, got {command_line:?}"
    );
    let withdrawn: BTreeSet<String> = command_line.into_iter().skip(3).collect();
    assert_eq!(
        withdrawn, published,
        "the withdrawal must name exactly the variables the publication sets"
    );
    assert_eq!(
        withdrawn,
        SESSION_VARIABLE_NAMES.map(str::to_owned).into(),
        "the withdrawal must name the four session variables"
    );

    assert!(
        session_environment(BackendChoice::Nested)
            .withdrawal()
            .is_none(),
        "a nested session must plan no withdrawal, it published nothing"
    );
    assert!(
        session_environment(BackendChoice::Headless)
            .withdrawal()
            .is_none(),
        "a headless session must plan no withdrawal, it published nothing"
    );
}
