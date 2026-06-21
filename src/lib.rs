use std::cmp::Ordering;
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum KsortError {
    MissingInput,
    UnknownFlag(String),
    MultipleInputs,
    Open { path: String, source: io::Error },
    EmptyKey { line: usize },
    NoDelimiter { line: usize },
}

impl fmt::Display for KsortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KsortError::MissingInput => write!(f, "missing input file"),
            KsortError::UnknownFlag(flag) => write!(f, "unknown flag: {flag}"),
            KsortError::MultipleInputs => write!(f, "only one input file is supported"),
            KsortError::Open { path, source } => write!(f, "cannot read {path}: {source}"),
            KsortError::EmptyKey { line } => write!(f, "empty key on line {line}"),
            KsortError::NoDelimiter { line } => write!(f, "missing '=' delimiter on line {line}"),
        }
    }
}

impl std::error::Error for KsortError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            KsortError::Open { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl KsortError {
    pub fn exit_code(&self) -> u8 {
        match self {
            KsortError::MissingInput
            | KsortError::UnknownFlag(_)
            | KsortError::MultipleInputs => 2,
            _ => 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub path: String,
    pub numeric: bool,
    pub reverse: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub value: String,
    pub raw: String,
    pub line_no: usize,
}

pub fn parse_args<I, S>(args: I) -> Result<Config, KsortError>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut path: Option<String> = None;
    let mut numeric = false;
    let mut reverse = false;

    for arg in args {
        let arg = arg.into();
        if arg == "--numeric" || arg == "-n" {
            numeric = true;
        } else if arg == "--reverse" || arg == "-r" {
            reverse = true;
        } else if arg.starts_with('-') {
            return Err(KsortError::UnknownFlag(arg));
        } else {
            if path.is_some() {
                return Err(KsortError::MultipleInputs);
            }
            path = Some(arg);
        }
    }

    let path = path.ok_or(KsortError::MissingInput)?;
    Ok(Config { path, numeric, reverse })
}

pub fn parse_line(raw: &str, line_no: usize) -> Result<Option<Entry>, KsortError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return Ok(None);
    }

    let (key_part, value_part) = trimmed
        .split_once('=')
        .ok_or(KsortError::NoDelimiter { line: line_no })?;
    let key = key_part.trim();
    let value = value_part.trim();
    if key.is_empty() {
        return Err(KsortError::EmptyKey { line: line_no });
    }

    Ok(Some(Entry {
        key: key.to_string(),
        value: value.to_string(),
        raw: trimmed.to_string(),
        line_no,
    }))
}

pub fn compare_keys(left: &str, right: &str, numeric: bool) -> Ordering {
    if numeric {
        if let (Ok(a), Ok(b)) = (left.parse::<i128>(), right.parse::<i128>()) {
            return a.cmp(&b);
        }
    }
    left.cmp(right)
}

pub fn sort_entries(entries: &mut [Entry], numeric: bool, reverse: bool) {
    entries.sort_by(|a, b| {
        let primary = compare_keys(&a.key, &b.key, numeric);
        let tied = if primary == Ordering::Equal {
            a.key.cmp(&b.key)
        } else {
            primary
        };
        if reverse {
            tied.reverse()
        } else {
            tied
        }
    });
}

pub fn sort_text(input: &str, numeric: bool, reverse: bool) -> Result<String, KsortError> {
    let mut entries = Vec::new();
    for (index, line) in input.lines().enumerate() {
        if let Some(entry) = parse_line(line, index + 1)? {
            entries.push(entry);
        }
    }
    sort_entries(&mut entries, numeric, reverse);

    let mut output = entries
        .iter()
        .map(|entry| entry.raw.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    if !output.is_empty() {
        output.push('\n');
    }
    Ok(output)
}

pub fn run(config: &Config) -> Result<String, KsortError> {
    let input = fs::read_to_string(&config.path).map_err(|source| KsortError::Open {
        path: config.path.clone(),
        source,
    })?;
    sort_text(&input, config.numeric, config.reverse)
}
