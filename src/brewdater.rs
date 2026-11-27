use serde::Deserialise;
use std::process::Command;

#[derive(Debug, Deserialize)]
struct OutdatedPackages {
    formulae: Vec<OutdatedPackage>,
    casks: Vec<OutdatedPackage>,
}

#[derive(Debug, Deserialize)]
struct App {
    name: String,
    installed_version: Option<String>,
    current_version: Option<String>,
    pinned: bool,
    pinned_version: Option<String>,
}

pub fn scanAppsOutdated() -> Vec<App> {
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
