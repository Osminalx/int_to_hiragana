use int_to_hiragana::cli::cli_logic::run;

#[cfg(test)]
mod cli_tests {
    use super::*;

    #[test]
    fn test_run_with_valid_number() {
        // Test the run function with valid numbers
        assert!(run("123".to_string()).is_ok());
        assert!(run("456".to_string()).is_ok());
        assert!(run("1".to_string()).is_ok());
        assert!(run("0".to_string()).is_ok());
        assert!(run("9999".to_string()).is_ok());
    }

    #[test]
    fn test_run_with_invalid_input() {
        // Test the run function with invalid inputs
        assert!(run("abc".to_string()).is_err());
        assert!(run("12.5".to_string()).is_err());
        assert!(run("-123".to_string()).is_err());
        assert!(run("".to_string()).is_err());
        assert!(run("  ".to_string()).is_err());
    }

    #[test]
    fn test_run_with_whitespace() {
        // Test that whitespace is properly trimmed
        assert!(run(" 123 ".to_string()).is_ok());
        assert!(run("\t456\n".to_string()).is_ok());
        assert!(run("  789  ".to_string()).is_ok());
    }

    #[test]
    fn test_run_with_large_numbers() {
        // Test with larger numbers
        assert!(run("10000".to_string()).is_ok());
        assert!(run("99999".to_string()).is_ok());
        assert!(run("123456".to_string()).is_ok());
    }

    #[test]
    fn test_run_with_edge_cases() {
        // Test edge cases
        assert!(run("100".to_string()).is_ok()); // The fixed hundred case
        assert!(run("300".to_string()).is_ok()); // Irregular hundred
        assert!(run("600".to_string()).is_ok()); // Irregular hundred
        assert!(run("800".to_string()).is_ok()); // Irregular hundred
        assert!(run("1000".to_string()).is_ok()); // Thousand
    }
}

#[cfg(test)]
mod error_handling_tests {
    use super::*;

    #[test]
    fn test_overflow_handling() {
        // Test with very large numbers that might cause overflow
        // u32::MAX is 4,294,967,295
        assert!(run("4294967295".to_string()).is_ok());
    }

    #[test]
    fn test_parse_error_types() {
        // Test different types of parsing errors
        let result = run("not_a_number".to_string());
        assert!(result.is_err());

        let result = run("123.456".to_string());
        assert!(result.is_err());

        let result = run("1e10".to_string());
        assert!(result.is_err());

        // Test number too large for u32
        let result = run("4294967296".to_string()); // u32::MAX + 1
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_and_whitespace_only() {
        // Test empty string
        let result = run("".to_string());
        assert!(result.is_err());

        // Test whitespace only
        let result = run("   ".to_string());
        assert!(result.is_err());

        // Test tab and newline only
        let result = run("\t\n".to_string());
        assert!(result.is_err());
    }
}

// Integration test to verify the full conversion pipeline
#[cfg(test)]
mod integration_pipeline_tests {
    use int_to_hiragana::converter::basic_numbers::convert_basic_number;

    #[test]
    fn test_full_conversion_pipeline() {
        // Test the complete pipeline from string input to hiragana output
        let test_cases = vec![
            ("0", "れい"),
            ("1", "いち"),
            ("10", "じゅう"),
            ("11", "じゅういち"),
            ("100", "ひゃく"),
            ("123", "ひゃくにじゅうさん"), // The bug we fixed
            ("300", "さんびゃく"),         // Irregular
            ("456", "よんひゃくごじゅうろく"),
            ("600", "ろっぴゃく"), // Irregular
            ("789", "ななひゃくはちじゅうきゅう"),
            ("800", "はっぴゃく"), // Irregular
            ("1000", "せん"),
            ("1234", "いちせんにひゃくさんじゅうよん"),
            ("9999", "きゅうせんきゅうひゃくきゅうじゅうきゅう"),
            ("10000", "まん"),
        ];

        for (input, expected) in test_cases {
            let num: u32 = input.parse().unwrap();
            let result = convert_basic_number(num);
            assert_eq!(result, expected, "Failed for input: {}", input);
        }
    }

    #[test]
    fn test_regression_hundred_duplication() {
        // Specific regression test for the hundred duplication bug
        let result = convert_basic_number(123);
        assert_eq!(result, "ひゃくにじゅうさん");

        // Ensure no duplication by counting occurrences
        assert_eq!(
            result.matches("ひゃく").count(),
            1,
            "Found duplicate 'ひゃく' in result: {}",
            result
        );

        // Test other hundreds to make sure they work correctly
        let test_cases = vec![
            (100, "ひゃく", 1),
            (200, "にひゃく", 1),
            (300, "さんびゃく", 1), // This uses the irregular form
            (400, "よんひゃく", 1),
            (500, "ごひゃく", 1),
            (600, "ろっぴゃく", 1), // This uses the irregular form
            (700, "ななひゃく", 1),
            (800, "はっぴゃく", 1), // This uses the irregular form
            (900, "きゅうひゃく", 1),
        ];

        for (num, expected, hyaku_count) in test_cases {
            let result = convert_basic_number(num);
            assert_eq!(result, expected, "Failed for number: {}", num);

            // Count occurrences of ひゃく/びゃく/ぴゃく
            let total_hyaku_variants = result.matches("ひゃく").count()
                + result.matches("びゃく").count()
                + result.matches("ぴゃく").count();
            assert_eq!(
                total_hyaku_variants, hyaku_count,
                "Incorrect number of hundred variants in result for {}: {}",
                num, result
            );
        }
    }
}
