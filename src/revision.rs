//! Shared by the browser, native library, and server. Both snapshots declare 0.1.0.
//! BLKit rejects extra manifest keys, so the Studio pin is a TOML comment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Revision {
    Current,
    Previous,
}

impl Revision {
    pub const SUPPORTED: [Self; 2] = [Self::Current, Self::Previous];
    pub const PREFIX: &str = "# bl-studio-revision: ";
    pub fn sha(self) -> &'static str {
        match self {
            Self::Current => "aa41751e20765f73f93cc3e2492ba4b858e8f871",
            Self::Previous => "6964798187067b4eeceb3389edfd6e7171d6c079",
        }
    }
    pub fn short(self) -> &'static str {
        &self.sha()[..7]
    }
    pub fn resolve(manifest: &str) -> Result<Self, String> {
        let doc = manifest
            .parse::<toml_edit::DocumentMut>()
            .map_err(|e| e.to_string())?;
        let version = doc
            .get("project")
            .and_then(|p| p.get("blkit"))
            .and_then(|v| v.as_str())
            .ok_or("Missing project.blkit in blkit.toml")?;
        if version != "0.1.0" {
            return Err(format!(
                "Unsupported BLKit version {version}. This build supports experiment-01 snapshots declaring 0.1.0."
            ));
        }
        let mut pins = manifest.lines().filter_map(|line| {
            line.trim()
                .strip_prefix("# bl-studio-revision:")
                .map(str::trim)
        });
        let Some(pin) = pins.next() else {
            return Ok(Self::Current);
        };
        if pins.next().is_some() {
            return Err("Multiple BL Studio revision pins in blkit.toml".into());
        }
        Self::SUPPORTED
            .into_iter()
            .find(|r| pin == r.sha() || pin == r.short())
            .ok_or_else(|| format!("Unsupported BLKit revision {pin}. Choose a bundled revision."))
    }
    pub fn pin(self, manifest: &str) -> String {
        let mut text = format!("{}{}\n", Self::PREFIX, self.sha());
        for line in manifest
            .split_inclusive('\n')
            .filter(|s| !s.trim_start().starts_with("# bl-studio-revision:"))
        {
            text.push_str(line);
        }
        text
    }
}
