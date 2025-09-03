//! Environment variable expansion utilities for fab.

use std::env;

/// Expands environment variables in a string.
///
/// Supports both $VAR and ${VAR} syntax. If an environment variable is not found,
/// returns an error with a descriptive message.
pub fn expand_env_vars(input: &str) -> anyhow::Result<String> {
    let mut result = String::new();
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '$' {
            if let Some(&next_ch) = chars.peek() {
                if next_ch == '{' {
                    // Handle ${VAR} syntax
                    chars.next(); // consume '{'
                    let mut var_name = String::new();
                    let mut found_closing_brace = false;

                    while let Some(var_ch) = chars.next() {
                        if var_ch == '}' {
                            found_closing_brace = true;
                            break;
                        }
                        var_name.push(var_ch);
                    }

                    if !found_closing_brace {
                        anyhow::bail!("Unclosed environment variable reference: ${{{}", var_name);
                    }

                    if var_name.is_empty() {
                        anyhow::bail!("Empty environment variable reference: ${{}}");
                    }

                    match env::var(&var_name) {
                        Ok(value) => result.push_str(&value),
                        Err(_) => anyhow::bail!("Environment variable '{}' not found", var_name),
                    }
                } else if next_ch.is_alphanumeric() || next_ch == '_' {
                    // Handle $VAR syntax
                    let mut var_name = String::new();

                    while let Some(&var_ch) = chars.peek() {
                        if var_ch.is_alphanumeric() || var_ch == '_' {
                            var_name.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }

                    if var_name.is_empty() {
                        result.push(ch); // just a standalone '$'
                    } else {
                        match env::var(&var_name) {
                            Ok(value) => result.push_str(&value),
                            Err(_) => {
                                anyhow::bail!("Environment variable '{}' not found", var_name)
                            }
                        }
                    }
                } else {
                    // Just a regular '$' followed by a non-variable character
                    result.push(ch);
                }
            } else {
                // '$' at end of string
                result.push(ch);
            }
        } else {
            result.push(ch);
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_expand_env_vars_simple() {
        unsafe {
            env::set_var("TEST_VAR", "hello");
        }
        assert_eq!(expand_env_vars("$TEST_VAR").unwrap(), "hello");
        unsafe {
            env::remove_var("TEST_VAR");
        }
    }

    #[test]
    fn test_expand_env_vars_braced() {
        unsafe {
            env::set_var("TEST_VAR", "world");
        }
        assert_eq!(expand_env_vars("${TEST_VAR}").unwrap(), "world");
        unsafe {
            env::remove_var("TEST_VAR");
        }
    }

    #[test]
    fn test_expand_env_vars_mixed() {
        unsafe {
            env::set_var("FIRST", "hello");
            env::set_var("SECOND", "world");
        }
        assert_eq!(
            expand_env_vars("$FIRST ${SECOND}!").unwrap(),
            "hello world!"
        );
        unsafe {
            env::remove_var("FIRST");
            env::remove_var("SECOND");
        }
    }

    #[test]
    fn test_expand_env_vars_in_path() {
        unsafe {
            env::set_var("INPUT_DIR", "src");
        }
        assert_eq!(expand_env_vars("$INPUT_DIR/**/*.c").unwrap(), "src/**/*.c");
        unsafe {
            env::remove_var("INPUT_DIR");
        }
    }

    #[test]
    fn test_expand_env_vars_missing_var() {
        let result = expand_env_vars("$NONEXISTENT_VAR");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("NONEXISTENT_VAR"));
    }

    #[test]
    fn test_expand_env_vars_unclosed_brace() {
        let result = expand_env_vars("${UNCLOSED");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Unclosed"));
    }

    #[test]
    fn test_expand_env_vars_empty_brace() {
        let result = expand_env_vars("${}");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Empty"));
    }

    #[test]
    fn test_expand_env_vars_no_expansion() {
        assert_eq!(
            expand_env_vars("no variables here").unwrap(),
            "no variables here"
        );
    }

    #[test]
    fn test_expand_env_vars_dollar_at_end() {
        assert_eq!(expand_env_vars("test$").unwrap(), "test$");
    }
}
