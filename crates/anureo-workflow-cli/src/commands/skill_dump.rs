use std::path::Path;

use anureo_workflow_skills::WORKFLOW_SKILL;
use anyhow::Result;

pub fn skill_dump(dir: &Path) -> Result<()> {
    let count = anureo_workflow_skills::write_to_dir(dir, &WORKFLOW_SKILL)?;
    println!(
        "Skill '{}' dumped to {} ({} files)",
        WORKFLOW_SKILL.name,
        dir.display(),
        count
    );
    Ok(())
}
