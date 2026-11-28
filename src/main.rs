mod scan;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let applist = scan::scanApps();
    let mut casklist = scan::scanCasks();
    let mut formulalist = scan::scanFormulaes();
    let outdated = scan::scanOutdated()?;

    scan::attachUpdates(&mut formulalist, &mut casklist, &outdated);
    for formula in &formulalist {
        if let Some(update) = &formula.update {
            println!("{} -> {}", formula.name, update.current_version);
        }
    }

    for cask in &casklist {
        if let Some(update) = &cask.update {
            println!("{} -> {}", cask.token, update.current_version);
        }
    }
    Ok(())
}
