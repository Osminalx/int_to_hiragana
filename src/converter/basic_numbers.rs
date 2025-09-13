use crate::converter::validator::complex_number_converter;
use crate::hiragana::mappings::NUM_MAP;

pub fn is_supported(num: u32) -> bool {
    NUM_MAP.contains_key(&num)
}

pub fn convert_basic_number(num: u32) -> String {
    if is_supported(num) {
        NUM_MAP.get(&num).unwrap().to_string()
    } else {
        complex_number_converter(num).unwrap()
    }
}
