use crate::hiragana::mappings::NUM_MAP;

pub fn complex_number_converter(num: u32) -> Result<String, String> {
    let mut result = String::new();

    // Handle ten-thousands (万)
    let ten_thousands = num / 10000;
    if ten_thousands > 0 {
        if let Some(h) = NUM_MAP.get(&ten_thousands) {
            result.push_str(h);
        } else {
            // For numbers like 12万, we need to convert the ten_thousands part recursively
            result.push_str(&complex_number_converter(ten_thousands)?);
        }
        result.push_str(NUM_MAP.get(&10000).unwrap());
    }

    // Handle thousands (千)
    let thousands = (num % 10000) / 1000;
    if thousands > 0 {
        if let Some(h) = NUM_MAP.get(&thousands) {
            result.push_str(h);
        } else {
            // For complex thousands, convert recursively
            result.push_str(&complex_number_converter(thousands)?);
        }
        result.push_str(NUM_MAP.get(&1000).unwrap());
    }

    let hundreds = (num % 1000) / 100;
    if hundreds > 0 {
        let key = hundreds * 100;

        // for irregularities: 300, 600, 800
        if let Some(h) = NUM_MAP.get(&key) {
            result.push_str(h);
        } else {
            // Only add the digit + hundred for regular cases (100, 200, 400, 500, 700, 900)
            if hundreds > 1 {
                if let Some(h) = NUM_MAP.get(&hundreds) {
                    result.push_str(h);
                }
            }
            result.push_str(NUM_MAP.get(&100).unwrap());
        }
    }
    let dozens = (num % 100) / 10;
    if dozens > 0 {
        if dozens == 1 {
            result.push_str(NUM_MAP.get(&10).unwrap());
        } else {
            if let Some(h) = NUM_MAP.get(&dozens) {
                result.push_str(h);
            }
            result.push_str(NUM_MAP.get(&10).unwrap());
        }
    }
    let units = num % 10;
    if units > 0 {
        if let Some(h) = NUM_MAP.get(&units) {
            result.push_str(h);
        }
    }

    Ok(result)
}
