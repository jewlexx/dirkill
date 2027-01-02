use std::str::FromStr;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Colour {
    Rgb { r: u8, g: u8, b: u8 },
    Tui(ratatui::style::Color),
}

impl FromStr for Colour {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn validate_chars(string: impl AsRef<str>) -> bool {
            string.as_ref().chars().all(|c| c.is_ascii_hexdigit())
        }

        fn validate_hex_len(len: usize) -> bool {
            !((len == 4 || len == 8) || (len != 3 && len != 6))
        }

        let hex_value = s.trim_start_matches('#');
        let hex_value_len = hex_value.len();

        if !validate_chars(hex_value) || !validate_hex_len(hex_value_len) {
            return Ok(Self::Tui(s.parse()?));
        }

        let valid_hex = if hex_value_len == 3 {
            let mut valid_hex = String::with_capacity(6);

            for c in hex_value.chars() {
                valid_hex.push(c);
                valid_hex.push(c);
            }

            valid_hex
        } else {
            hex_value.to_string()
        };

        let hex_u32 = u32::from_str_radix(&valid_hex, 16)?;

        #[allow(clippy::cast_possible_truncation)]
        let r = (hex_u32 >> 16) as u8;
        let g = ((hex_u32 >> 8) & 0x00FF) as u8;
        let b = (hex_u32 & 0x0000_00FF) as u8;

        // TMP
        Ok(Self::Rgb { r, g, b })
    }
}

impl std::fmt::Display for Colour {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Colour::Rgb { r, g, b } => write!(f, "#{r:#02x}{g:#02x}{b:#02x}"),
            Colour::Tui(color) => std::fmt::Display::fmt(color, f),
        }
    }
}

impl From<Colour> for ratatui::style::Color {
    fn from(value: Colour) -> Self {
        match value {
            Colour::Rgb { r, g, b } => Self::Rgb(r, g, b),
            Colour::Tui(x) => x,
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::*;

    use super::*;

    #[test]
    fn test_parse_hex() {
        assert_eq!(
            Colour::from_str("#fff").unwrap(),
            Colour::Rgb {
                r: 255,
                g: 255,
                b: 255
            },
        );
        assert_eq!(
            Colour::from_str("#000").unwrap(),
            Colour::Rgb { r: 0, g: 0, b: 0 }
        );
        assert_eq!(
            Colour::from_str("#c19c00").unwrap(),
            Colour::Rgb {
                r: 193,
                g: 156,
                b: 0,
            }
        );
    }

    #[rstest]
    #[case("fff", "fff")]
    #[case("#fff", "fff")]
    fn test_trim_start_matches(#[case] raw_hex: &str, #[case] expected: &str) {
        assert_eq!(raw_hex.trim_start_matches('#'), expected);
    }
}
