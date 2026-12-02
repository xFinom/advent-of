pub fn status_line(agent: &str, task: &str, percent: u32) -> String {
    return String::from(format!(
        "[{}] {}: {}%",
        agent.trim().to_uppercase(),
        task.trim(),
        if percent >= 100 { 100 } else { percent }
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_status_line() {
        let line = status_line("claus-1", "Sorting letters", 42);

        assert_eq!(line, "[CLAUS-1] Sorting letters: 42%");
    }

    #[test]
    fn trims_values_and_caps_percentage() {
        let line = status_line("  claus-1 ", " Wrapping gifts ", 250);

        assert_eq!(line, "[CLAUS-1] Wrapping gifts: 100%");
    }
}
