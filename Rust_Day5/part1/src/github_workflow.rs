use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Workflow {
    pub name: String,
    pub on: Vec<String>,
    pub jobs: std::collections::BTreeMap<String, Job>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Job {
    pub runs_on: String,
    pub steps: Vec<Step>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Step {
    pub name: Option<String>,
    pub uses: Option<String>,
    pub run: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn serialize_workflow_to_yaml() {
        let mut jobs = std::collections::BTreeMap::new();
        jobs.insert(
            "build".to_string(),
            Job {
                runs_on: "ubuntu-latest".to_string(),
                steps: vec![
                    Step {
                        name: Some("Checkout code".to_string()),
                        uses: Some("actions/checkout@v2".to_string()),
                        run: None,
                    },
                    Step {
                        name: Some("Run tests".to_string()),
                        uses: None,
                        run: Some("cargo test".to_string()),
                    },
                ],
            },
        );
        let workflow = Workflow {
            name: "CI".to_string(),
            on: vec!["push".to_string(), "pull_request".to_string()],
            jobs,
        };
        let yaml = serde_yaml::to_string(&workflow).unwrap();
        println!("{}", yaml);
        // Optionally, assert that the YAML contains expected keys
        assert!(yaml.contains("name: CI"));
        assert!(yaml.contains("runs_on: ubuntu-latest"));
    }
}
