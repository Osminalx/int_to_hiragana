use int_to_hiragana::converter::basic_numbers::{convert_basic_number, is_supported};
use int_to_hiragana::converter::validator::complex_number_converter;

#[cfg(test)]
mod basic_number_tests {
    use super::*;

    #[test]
    fn test_single_digits() {
        assert_eq!(convert_basic_number(0), "れい");
        assert_eq!(convert_basic_number(1), "いち");
        assert_eq!(convert_basic_number(2), "に");
        assert_eq!(convert_basic_number(3), "さん");
        assert_eq!(convert_basic_number(4), "よん");
        assert_eq!(convert_basic_number(5), "ご");
        assert_eq!(convert_basic_number(6), "ろく");
        assert_eq!(convert_basic_number(7), "なな");
        assert_eq!(convert_basic_number(8), "はち");
        assert_eq!(convert_basic_number(9), "きゅう");
    }

    #[test]
    fn test_tens() {
        assert_eq!(convert_basic_number(10), "じゅう");
        assert_eq!(convert_basic_number(11), "じゅういち");
        assert_eq!(convert_basic_number(15), "じゅうご");
        assert_eq!(convert_basic_number(20), "にじゅう");
        assert_eq!(convert_basic_number(25), "にじゅうご");
        assert_eq!(convert_basic_number(99), "きゅうじゅうきゅう");
    }

    #[test]
    fn test_hundreds() {
        // Regular hundreds
        assert_eq!(convert_basic_number(100), "ひゃく");
        assert_eq!(convert_basic_number(123), "ひゃくにじゅうさん");
        assert_eq!(convert_basic_number(200), "にひゃく");
        assert_eq!(convert_basic_number(250), "にひゃくごじゅう");

        // Irregular hundreds
        assert_eq!(convert_basic_number(300), "さんびゃく");
        assert_eq!(convert_basic_number(345), "さんびゃくよんじゅうご");
        assert_eq!(convert_basic_number(600), "ろっぴゃく");
        assert_eq!(convert_basic_number(678), "ろっぴゃくななじゅうはち");
        assert_eq!(convert_basic_number(800), "はっぴゃく");
        assert_eq!(convert_basic_number(890), "はっぴゃくきゅうじゅう");
    }

    #[test]
    fn test_thousands() {
        assert_eq!(convert_basic_number(1000), "せん");
        assert_eq!(convert_basic_number(1234), "いちせんにひゃくさんじゅうよん");
        assert_eq!(convert_basic_number(2000), "にせん");
        assert_eq!(convert_basic_number(5678), "ごせんろっぴゃくななじゅうはち");
        assert_eq!(
            convert_basic_number(9999),
            "きゅうせんきゅうひゃくきゅうじゅうきゅう"
        );
    }

    #[test]
    fn test_ten_thousands() {
        assert_eq!(convert_basic_number(10000), "まん");
        assert_eq!(
            convert_basic_number(12345),
            "いちまんにせんさんびゃくよんじゅうご"
        );
        assert_eq!(convert_basic_number(20000), "にまん");
        assert_eq!(convert_basic_number(50000), "ごまん");
        assert_eq!(
            convert_basic_number(99999),
            "きゅうまんきゅうせんきゅうひゃくきゅうじゅうきゅう"
        );
    }

    #[test]
    fn test_is_supported_function() {
        // Test basic numbers that should be directly supported
        assert!(is_supported(0));
        assert!(is_supported(1));
        assert!(is_supported(10));
        assert!(is_supported(100));
        assert!(is_supported(300)); // irregular
        assert!(is_supported(600)); // irregular
        assert!(is_supported(800)); // irregular
        assert!(is_supported(1000));
        assert!(is_supported(10000));
        assert!(is_supported(100000000));

        // Test numbers that should NOT be directly supported (need complex conversion)
        assert!(!is_supported(11));
        assert!(!is_supported(123));
        assert!(!is_supported(456));
        assert!(!is_supported(1234));
    }

    #[test]
    fn test_edge_cases() {
        // Test numbers with zeros
        assert_eq!(convert_basic_number(101), "ひゃくいち");
        assert_eq!(convert_basic_number(1001), "いちせんいち");
        assert_eq!(convert_basic_number(1010), "いちせんじゅう");
        assert_eq!(convert_basic_number(1100), "いちせんひゃく");

        // Test round numbers
        assert_eq!(convert_basic_number(2000), "にせん");
        assert_eq!(convert_basic_number(3000), "さんせん");
    }
}

#[cfg(test)]
mod complex_converter_tests {
    use super::*;

    #[test]
    fn test_complex_converter_success() {
        // Test the complex converter directly
        assert_eq!(complex_number_converter(123).unwrap(), "ひゃくにじゅうさん");
        assert_eq!(
            complex_number_converter(456).unwrap(),
            "よんひゃくごじゅうろく"
        );
        assert_eq!(
            complex_number_converter(789).unwrap(),
            "ななひゃくはちじゅうきゅう"
        );
        assert_eq!(complex_number_converter(1000).unwrap(), "いちせん");
        assert_eq!(
            complex_number_converter(2345).unwrap(),
            "にせんさんびゃくよんじゅうご"
        );
    }

    #[test]
    fn test_complex_converter_irregularities() {
        // Test irregular hundreds through complex converter
        assert_eq!(
            complex_number_converter(321).unwrap(),
            "さんびゃくにじゅういち"
        );
        assert_eq!(
            complex_number_converter(654).unwrap(),
            "ろっぴゃくごじゅうよん"
        );
        assert_eq!(
            complex_number_converter(876).unwrap(),
            "はっぴゃくななじゅうろく"
        );
    }

    #[test]
    fn test_hundreds_fix() {
        // Specifically test the fix for the hundred duplication bug
        let result = complex_number_converter(100).unwrap();
        assert_eq!(result, "ひゃく");
        // Ensure it doesn't contain duplicate "ひゃく"
        assert_eq!(result.matches("ひゃく").count(), 1);

        let result = complex_number_converter(123).unwrap();
        assert_eq!(result, "ひゃくにじゅうさん");
        // Ensure it doesn't contain duplicate "ひゃく"
        assert_eq!(result.matches("ひゃく").count(), 1);
    }
}
