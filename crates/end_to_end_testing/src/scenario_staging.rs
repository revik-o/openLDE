use std::collections::BTreeSet;
use std::fs::{copy, create_dir_all, hard_link, remove_dir_all};
use std::io::Result as InputOutputResult;
use std::path::Path;

use crate::scenario::Scenario;
use crate::step::Step;

pub(crate) const GUEST_AGENT: &str = "scenario_guest";
pub(crate) const STAGED_SCENARIO: &str = "scenario.toml";

fn place(source: &Path, destination: &Path) -> InputOutputResult<()> {
    hard_link(source, destination).or_else(|_| copy(source, destination).map(drop))
}

fn launched_applications(scenario: &Scenario) -> BTreeSet<&str> {
    scenario
        .steps
        .iter()
        .filter_map(|step| match step {
            Step::Launch { application } => Some(application.as_str()),
            _ => None,
        })
        .collect()
}

pub(crate) fn stage_build(
    scenario: &Scenario,
    (binaries, scenario_path): (&Path, &Path),
    staging: &Path,
) -> InputOutputResult<()> {
    if staging.exists() {
        remove_dir_all(staging)?;
    }
    create_dir_all(staging)?;
    launched_applications(scenario)
        .into_iter()
        .filter(|name| binaries.join(name).is_file())
        .chain([GUEST_AGENT])
        .try_for_each(|name| place(&binaries.join(name), &staging.join(name)))?;
    copy(scenario_path, staging.join(STAGED_SCENARIO)).map(drop)
}
