use std::{
    fmt::Display,
    path::{Path, PathBuf},
    process::ExitCode,
};

use colored::{ColoredString, Colorize};
use regex::Regex;

use crate::{
    operations::model::SearchFilter,
    registry::model::{Entry, Release},
    state::State,
};

pub enum OperationResult {
    Success,
    Failure,
}

pub enum PackageSelection {
    Specific(Vec<String>),
    All,
}

impl From<OperationResult> for ExitCode {
    fn from(res: OperationResult) -> Self {
        match res {
            OperationResult::Success => Self::SUCCESS,
            OperationResult::Failure => Self::FAILURE,
        }
    }
}

#[derive(Copy, Clone)]
pub enum VersionDisplay {
    Installed,
    RegistryIfMatches,
}

#[derive(Copy, Clone)]
pub enum Action {
    Install,
    Remove,
    Sync,
}

impl Action {
    pub const fn verb_base(&self) -> &'static str {
        match self {
            Action::Install => "install",
            Action::Remove => "remove",
            Action::Sync => "sync",
        }
    }

    pub const fn gerund(&self) -> &'static str {
        match self {
            Action::Install => "Installing",
            Action::Remove => "Removing",
            Action::Sync => "Syncing",
        }
    }

    pub const fn past_participle(&self) -> &'static str {
        match self {
            Action::Install => "installed",
            Action::Remove => "not installed",
            Action::Sync => "synced",
        }
    }

    pub const fn noun(&self) -> &'static str {
        match self {
            Action::Install => "installation",
            Action::Remove => "removal",
            Action::Sync => "sync",
        }
    }

    pub fn should_skip(&self, state: &State, entry: &Entry) -> bool {
        match self {
            Action::Remove => !state.package_exists(&entry.name),
            Action::Install | Action::Sync => state
                .get_package(&entry.name)
                .is_some_and(|installed| installed.version == entry.source.purl.version),
        }
    }

    pub const fn marker(&self) -> Marker {
        match self {
            Action::Install => Marker::Installed,
            Action::Remove => Marker::NotInstalled,
            Action::Sync => Marker::Synced,
        }
    }

    pub const fn to_display(self) -> VersionDisplay {
        match self {
            Action::Install => VersionDisplay::RegistryIfMatches,
            Action::Remove | Action::Sync => VersionDisplay::Installed,
        }
    }
}

pub enum Marker {
    Installed,
    NotInstalled,
    Synced,
    NotSynced,
    Latest,
    NotInRegistry,
}

pub trait MarkerColors: Colorize {
    fn installed_color(self) -> ColoredString {
        self.green()
    }

    fn not_installed_color(self) -> ColoredString {
        self.yellow()
    }

    fn synced_color(self) -> ColoredString {
        self.purple()
    }

    fn not_synced_color(self) -> ColoredString {
        self.bright_magenta()
    }

    fn latest_color(self) -> ColoredString {
        self.cyan()
    }

    fn not_in_registry_color(self) -> ColoredString {
        self.red()
    }
}

impl<T: Colorize> MarkerColors for T {}

impl Marker {
    pub fn render(&self) -> String {
        match self {
            Marker::Installed => "(installed)".installed_color(),
            Marker::NotInstalled => "(not installed)".not_installed_color(),
            Marker::Synced => "(synced)".synced_color(),
            Marker::NotSynced => "(not synced)".not_synced_color(),
            Marker::Latest => "(latest)".latest_color(),
            Marker::NotInRegistry => "(not in registry)".not_in_registry_color(),
        }
        .to_string()
    }
}

impl Display for SearchFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use SearchFilter::*;
        match self {
            Name => write!(f, "name"),
            Version => write!(f, "version"),
            Description => write!(f, "description"),
            License => write!(f, "license"),
            Language => write!(f, "language"),
            Category => write!(f, "category"),
            Source => write!(f, "source"),
        }
    }
}

pub struct SearchQuery {
    pub pattern: Regex,
    pub filters: Vec<SearchFilter>,
}

impl SearchQuery {
    pub fn matches(&self, entry: &Entry) -> bool {
        let active: &[SearchFilter] = if self.filters.is_empty() {
            &[SearchFilter::Name] // only names; default behavior
        } else {
            &self.filters
        };

        active.iter().any(|f| match f {
            SearchFilter::Name => self.pattern.is_match(&entry.name),
            SearchFilter::Version => self.pattern.is_match(&entry.source.purl.version),
            SearchFilter::Description => self.pattern.is_match(&entry.description),
            SearchFilter::License => entry.licenses.iter().any(|l| self.pattern.is_match(l)),
            SearchFilter::Language => entry.languages.iter().any(|l| self.pattern.is_match(l)),
            SearchFilter::Category => entry
                .categories
                .iter()
                .any(|c| self.pattern.is_match(&c.to_string())),
            SearchFilter::Source => self.pattern.is_match(&entry.source.purl.kind.to_string()),
        })
    }

    pub fn matches_name(&self, name: &str) -> bool {
        let name_is_active =
            self.filters.is_empty() || self.filters.iter().any(|f| matches!(f, SearchFilter::Name));

        name_is_active && self.pattern.is_match(name)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShowFilters {
    pub bins: bool,
    pub languages: bool,
    pub categories: bool,
}

impl ShowFilters {
    const ALL: Self = Self {
        bins: true,
        languages: true,
        categories: true,
    };

    pub fn from_raw_flags(bins: bool, languages: bool, categories: bool, all: bool) -> Self {
        if all {
            // ignore the others and enable all flags
            Self::ALL
        } else {
            Self {
                bins,
                languages,
                categories,
            }
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Output<'a> {
    pub output: &'a [PathBuf],
    pub mode: OutputMode,
}

impl<'a> Output<'a> {
    pub fn new(output: &'a [PathBuf], mode: OutputMode) -> Self {
        Self { output, mode }
    }
}

/// groups flags used in 'list' and 'search' commands.
#[derive(Copy, Clone, Debug)]
pub struct ListFlags {
    pub installed: bool,
    pub verbose: bool,
}

impl ListFlags {
    pub fn new(installed: bool, verbose: bool) -> Self {
        Self { installed, verbose }
    }
}

#[derive(Clone, Copy)]
pub struct WriteOptions {
    pub display: VersionDisplay,
    pub verbose: bool,
    pub show_marker: bool,
    pub columns: ShowFilters,
}

impl From<ListFlags> for WriteOptions {
    fn from(flags: ListFlags) -> Self {
        Self {
            display: if flags.installed {
                VersionDisplay::Installed
            } else {
                VersionDisplay::RegistryIfMatches
            },

            verbose: flags.verbose,
            show_marker: !flags.installed,
            columns: Default::default(),
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub enum OutputMode {
    Directory,
    File,
}

impl OutputMode {
    pub fn join_if_dir(&self, a: &Path, b: impl AsRef<Path>) -> PathBuf {
        match self {
            OutputMode::Directory => a.join(b),
            OutputMode::File => a.into(),
        }
    }
}

pub enum AcceptSync {
    No,
    YesWithPackages,
    YesNoPackages,
}

#[derive(Copy, Clone)]
pub enum ReleaseVersion<'a> {
    Latest,
    Other(&'a str),
}

impl<'a> ReleaseVersion<'a> {
    pub fn new(version: &'a str) -> Self {
        if version.to_lowercase() == "latest" {
            Self::Latest
        } else {
            Self::Other(version)
        }
    }

    pub fn is_latest(&self) -> bool {
        matches!(self, Self::Latest)
    }
}

// the downloaded release with its Release struct and downloaded JSON raw data.
// also, a bool telling this is the latest or not.
pub struct DownloadedRelease {
    pub release: Release,
    pub bytes: Vec<u8>,
    pub is_latest: bool,
}
