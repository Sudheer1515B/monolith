use serde::Deserialize;
use std::process::Command;

#[derive(Deserialize)]
struct Report {
    #[serde(rename = "SPApplicationsDataType")]
    apps: Vec<App>,
}

#[derive(Deserialize)]
pub struct App {
    pub _name: String,
    pub version: Option<String>,
    pub path: Option<String>,
    pub obtained_from: Option<String>,
}

pub fn scanApps() -> Vec<App> {
    let output = Command::new("system_profiler")
        .args(["SPApplicationsDataType", "-json"])
        .output()
        .expect("failed at runnin sysprofiler");

    if output.status.success() {
        let report: Report = serde_json::from_slice(&output.stdout).expect("Bad JSON");
        let mut neededVec = Vec::<App>::new();

        for x in report.apps {
            let y = x.path.as_deref();
            let z = y.unwrap_or("").split('/');
            let mut count: u64 = 0;
            for components in z {
                if components == "Applications" {
                    count += 1;
                }
            }
            if count == 1 {
                neededVec.push(x);
            }
        }
        neededVec.sort_by_key(|app| app._name.to_lowercase());
        neededVec
    } else {
        eprint!("stderr: {}", String::from_utf8_lossy(&output.stderr));
        Vec::new()
    }
}

#[derive(Deserialize)]
struct ReportBrew {
    #[serde(rename = "formulae")]
    formulas: Vec<Formulas>,
    casks: Vec<Casks>,
}

#[derive(Deserialize)]
pub struct Formulas {
    pub name: String,
    pub desc: Option<String>,
    pub homepage: Option<String>,
    pub installed: Vec<Installed>,

    #[serde(skip)]
    pub update: Option<OutdatedPackage>,
}

#[derive(Deserialize)]
pub struct Installed {
    pub version: Option<String>,
    pub time: Option<i64>,
    pub installed_on_request: bool,
}

#[derive(Deserialize)]
pub struct Casks {
    pub token: String,
    pub name: Vec<String>,
    pub desc: Option<String>,
    pub homepage: Option<String>,
    pub installed: Option<String>,
    pub installed_time: Option<i64>,

    #[serde(skip)]
    pub update: Option<OutdatedPackage>,
}

pub fn scanFormulaes() -> Vec<Formulas> {
    let output = Command::new("brew")
        .args(["info", "--json=v2", "--installed"])
        .output()
        .expect("scanFormulaes for Brew failed");
    if output.status.success() {
        let mut report: ReportBrew = serde_json::from_slice(&output.stdout).expect("Bad JSON");
        let mut neededFormulas = Vec::<Formulas>::new();
        //i hate you rust ownership
        for formula in report.formulas {
            if formula
                .installed
                .iter()
                .any(|x| x.installed_on_request)
            {
                neededFormulas.push(formula);
            }
        }
        neededFormulas.sort_by_key(|formula| formula.name.to_lowercase());
        neededFormulas
    } else {
        eprintln!("stderr: {}", String::from_utf8_lossy(&output.stderr));
        Vec::<Formulas>::new()
    }
}

pub fn scanCasks() -> Vec<Casks> {
    let output = Command::new("brew")
        .args(["info", "--json=v2", "--installed"])
        .output()
        .expect("scanCasks for Brew failed");
    if output.status.success() {
        let mut report: ReportBrew = serde_json::from_slice(&output.stdout).expect("Bad JSON");
        report.casks
    } else {
        eprintln!("stderr: {}", String::from_utf8_lossy(&output.stderr));
        Vec::<Casks>::new()
    }
}

#[derive(Debug, Deserialize)]
pub struct OutdatedPackages {
    pub formulae: Vec<OutdatedPackage>,
    pub casks: Vec<OutdatedPackage>,
}

#[derive(Debug, Deserialize)]
pub struct OutdatedPackage {
    pub name: String,
    pub installed_versions: Vec<String>,
    pub current_version: String,
    pub pinned: bool,
    pub pinned_version: Option<String>,
    #[serde(skip)]
    pub update: Option<OutdatedPackage>,
}

pub fn scan_outdated() -> Result<OutdatedPackages, Box<dyn std::error::Error>> {
    let output = Command::new("brew")
        .args(["outdated", "--json=v2"])
        .output()?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr)
            .into_owned()
            .into());
    }

    let packages: OutdatedPackages = serde_json::from_slice(&output.stdout)?;

    Ok(packages)
}

pub fn attach_updates(formulas: &mut [Formulas], casks: &mut [casks], outdated: &OutdatedPackages) {
    for formula in formulas {
        formula.update = outdated
            .formulae
            .iter()
            .find(|x| x.name == formula.name)
            .cloned();
    }
    for cask in casks {
        cask.update = outdated
            .casks
            .iter()
            .find(|x| x.name == cask.token)
            .cloned();
    }
}
