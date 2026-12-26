use crate::error::DeviceError;

const ONLY_WEB: &str = "The web preview opens http and https addresses only.";

pub fn web_address(target: &str) -> Result<String, DeviceError> {
    let target = target.trim();
    let lower = target.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Ok(target.to_owned());
    }
    let has_scheme = match target.split_once(':') {
        Some((before, after)) => {
            target.contains("://")
                || (before.chars().all(|letter| letter.is_ascii_alphabetic())
                    && !after.starts_with(|digit: char| digit.is_ascii_digit()))
        }
        None => false,
    };
    if has_scheme || target.is_empty() || target.contains(char::is_whitespace) {
        return Err(DeviceError::Refused(ONLY_WEB.to_owned()));
    }
    Ok(format!("http://{target}"))
}
