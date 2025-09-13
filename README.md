# 🌸 Int to Hiragana Converter

A simple and colorful command-line tool that converts integers to their Japanese hiragana representation.

## ✨ Features

- 🔢 **Number Conversion**: Convert integers (0-999,999+) to hiragana
- 🎨 **Colorful Output**: Beautiful, colored terminal interface
- 🏗️ **Modular Design**: Clean, well-structured Rust codebase
- ✅ **Comprehensive Testing**: Full test suite with 20+ test cases
- 🚀 **Fast & Lightweight**: Minimal dependencies, quick execution

## 📦 Installation

### Prerequisites
- [Rust](https://rustup.rs/) (2024 edition or later)

### Clone and Build
```bash
git clone https://github.com/Osminalx/int_to_hiragana.git
cd int_to_hiragana
cargo build --release
```

## 🚀 Usage

### Basic Usage
```bash
cargo run -- <number>
```

### Examples
```bash
# Convert 123
cargo run -- 123
# Output: ひゃくにじゅうさん

# Convert 456
cargo run -- 456
# Output: よんひゃくごじゅうろく

# Convert large numbers
cargo run -- 123456
# Output: じゅうにまんさんせんよんひゃくごじゅうろく
```

### Sample Output
```
🌸 Int to Hiragana Converter 🌸

Input number: 123456
Hiragana result: じゅうにまんさんせんよんひゃくごじゅうろく

✨ Conversion complete! ✨
```

## 🔧 Development

### Project Structure
```
src/
├── main.rs              # Entry point
├── lib.rs               # Library exports
├── cli/                 # CLI interface
│   ├── mod.rs
│   └── cli_logic.rs     # Main CLI logic
├── converter/           # Number conversion logic
│   ├── mod.rs
│   ├── basic_numbers.rs # Basic number handling
│   └── validator.rs     # Complex number conversion
└── hiragana/            # Japanese mappings
    ├── mod.rs
    └── mappings.rs      # Number-to-hiragana mappings

tests/
├── converter_tests.rs   # Unit tests
└── integration_tests.rs # Integration tests
```

### Running Tests
```bash
# Run all tests
cargo test

# Run specific test file
cargo test --test converter_tests
cargo test --test integration_tests

# Run with verbose output
cargo test -- --nocapture
```

### Dependencies
- **[once_cell](https://crates.io/crates/once_cell)** - Lazy static initialization for mappings
- **[colored](https://crates.io/crates/colored)** - Terminal colors and styling

## 📚 How It Works

### Number System Support
The converter handles the Japanese number system including:

- **Basic digits**: 0-9 (れい, いち, に, さん...)
- **Tens**: 10-90 (じゅう, にじゅう, さんじゅう...)
- **Hundreds**: 100-900 (ひゃく, にひゃく, さんびゃく...)
- **Irregular hundreds**: 300 (さんびゃく), 600 (ろっぴゃく), 800 (はっぴゃく)
- **Thousands**: 1000-9000 (せん, にせん, さんせん...)
- **Ten-thousands**: 10000+ (まん, にまん, じゅうまん...)

### Algorithm
1. **Direct Mapping**: Check if number exists in basic mappings
2. **Complex Conversion**: Break down larger numbers into components:
   - Ten-thousands (万) place
   - Thousands (千) place  
   - Hundreds (百) place
   - Tens (十) place
   - Units place
3. **Recursive Processing**: Handle complex multi-digit components
4. **Special Cases**: Apply irregular pronunciation rules

## 🧪 Testing

The project includes comprehensive tests covering:

### Unit Tests (`converter_tests.rs`)
- ✅ Single digits (0-9)
- ✅ Tens (10-99)
- ✅ Hundreds including irregularities (100-999)
- ✅ Thousands (1000-9999)
- ✅ Ten-thousands (10000+)
- ✅ Edge cases and special numbers
- ✅ Regression tests for bug fixes

### Integration Tests (`integration_tests.rs`)
- ✅ CLI functionality
- ✅ Error handling (invalid inputs)
- ✅ Whitespace trimming
- ✅ Full conversion pipeline
- ✅ Parse error scenarios

**Test Coverage**: 20 test functions ensuring reliability

## 🎯 Examples by Range

| Range | Example | Input | Output |
|-------|---------|-------|--------|
| 0-9 | Single digits | `5` | `ご` |
| 10-99 | Tens | `23` | `にじゅうさん` |
| 100-999 | Hundreds | `456` | `よんひゃくごじゅうろく` |
| 1000-9999 | Thousands | `1234` | `いちせんにひゃくさんじゅうよん` |
| 10000+ | Ten-thousands | `12345` | `いちまんにせんさんびゃくよんじゅうご` |

## 🚨 Error Handling

The tool gracefully handles various error conditions:
- Invalid input (non-numeric strings)
- Empty input
- Numbers too large for u32
- Decimal numbers

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Add tests for new functionality
5. Run the test suite (`cargo test`)
6. Commit your changes (`git commit -m 'Add amazing feature'`)
7. Push to the branch (`git push origin feature/amazing-feature`)
8. Open a Pull Request

## 📝 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Inspired by the beauty of the Japanese language
- Built with ❤️ using Rust
- Thanks to the Rust community for excellent crates

---

**Made with 🦀 Rust and 🌸 Japanese aesthetics**
