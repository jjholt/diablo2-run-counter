use std::path::PathBuf;

// ------------------------------------------------------------------ //
//  PathEditState
// ------------------------------------------------------------------ //

#[derive(Debug, Clone, Default)]
pub struct PathEditState {
    pub input: String,
    pub completions: Vec<PathBuf>,
    pub completion_index: Option<usize>,
}

impl PathEditState {
    pub fn new(current: &str) -> Self {
        Self {
            input: current.to_string(),
            completions: vec![],
            completion_index: None,
        }
    }

    pub fn push(&mut self, c: char) {
        self.input.push(c);
        // Reset completions on any new character
        self.completions.clear();
        self.completion_index = None;
    }

    pub fn pop(&mut self) {
        self.input.pop();
        self.completions.clear();
        self.completion_index = None;
    }

    /// Cycles through directory completions on Tab.
    pub fn tab_complete(&mut self) {
        if self.completions.is_empty() {
            self.completions = compute_completions(&self.input);
        }

        if self.completions.is_empty() {
            return;
        }

        let next = match self.completion_index {
            None => 0,
            Some(i) => (i + 1) % self.completions.len(),
        };

        self.input = self.completions[next].to_string_lossy().to_string();
        self.completion_index = Some(next);
    }
}

// ------------------------------------------------------------------ //
//  Tab completion helper
// ------------------------------------------------------------------ //

fn expand_tilde(path: &str) -> String {
    if path.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            return format!("{}/{}", home.display(), &path[2..]);
        }
    }
    path.to_string()
}

pub fn compute_completions(input: &str) -> Vec<PathBuf> {
    let expanded = expand_tilde(input);
    let path = PathBuf::from(&expanded);

    let (dir, prefix) = if expanded.ends_with('/') {
        (path.clone(), String::new())
    } else {
        let parent = path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let file = path
            .file_name()
            .and_then(|f| f.to_str())
            .unwrap_or("")
            .to_string();
        (parent, file)
    };

    let Ok(entries) = std::fs::read_dir(&dir) else {
        return vec![];
    };

    entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter(|e| {
            e.file_name()
                .to_str()
                .map(|n| n.starts_with(&prefix))
                .unwrap_or(false)
        })
        .map(|e| e.path())
        .collect()
}
