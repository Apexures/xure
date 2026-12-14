const MAX_EXPR_LEN: usize = 2048;
const MAX_PARSE_DEPTH: usize = 64;

/// Offline instant calculator supporting +, -, *, /, %, ^, parentheses, sqrt, abs, sin, cos, pi, e.
pub fn eval_math(input: &str) -> Option<f64> {
    let trimmed = input.trim().trim_end_matches('=').trim();
    if trimmed.is_empty() || trimmed.len() > MAX_EXPR_LEN {
        return None;
    }
    let tokens = tokenize(trimmed)?;
    if tokens.is_empty() {
        return None;
    }
    let mut parser = Parser { tokens, pos: 0, depth: 0 };
    let val = parser.parse_expr()?;
    if parser.pos != parser.tokens.len() || !val.is_finite() {
        return None;
    }
    Some(val)
}

pub fn format_number(val: f64) -> String {
    if !val.is_finite() {
        return "0".to_string();
    }
    let abs = val.abs();
    if abs < 1e-12 {
        return "0".to_string();
    }
    if abs >= 1e15 || abs < 1e-4 {
        let s = format!("{val:.4e}");
        if let Some((mant, exp)) = s.split_once('e') {
            let trimmed = mant.trim_end_matches('0').trim_end_matches('.');
            return format!("{trimmed}e{exp}");
        }
        return s;
    }
    let scaled = (abs * 10_000.0).round() as u128;
    if scaled == 0 {
        return "0".to_string();
    }
    let int_part = scaled / 10_000;
    let frac = scaled % 10_000;
    let sign = if val < 0.0 { "-" } else { "" };
    if frac == 0 {
        format!("{sign}{}", format_u128_commas(int_part))
    } else {
        let fstr = format!("{frac:04}");
        let trimmed = fstr.trim_end_matches('0');
        format!("{sign}{}.{}", format_u128_commas(int_part), trimmed)
    }
}

/// Formats monetary amounts cleanly with thousand separators and currency-appropriate decimals.
pub fn format_currency(val: f64, code: &str) -> String {
    if !val.is_finite() {
        return "0".to_string();
    }
    let zero_dec = matches!(
        code.to_ascii_uppercase().as_str(),
        "IDR" | "JPY" | "KRW" | "VND"
    );
    let abs = val.abs();
    if abs >= 1e15 {
        return format!("{val:.3e}");
    }

    if zero_dec && abs >= 10.0 {
        let rounded = abs.round() as u128;
        let sign = if val < 0.0 && rounded > 0 { "-" } else { "" };
        return format!("{sign}{}", format_u128_commas(rounded));
    }

    let decimals: u32 = if abs > 0.0 && abs < 0.05 { 4 } else { 2 };
    let factor_u: u128 = 10u128.pow(decimals);
    let scaled = (abs * factor_u as f64).round() as u128;
    if scaled == 0 {
        return if zero_dec { "0".to_string() } else { "0.00".to_string() };
    }
    let sign = if val < 0.0 { "-" } else { "" };
    let int_part = scaled / factor_u;
    let frac_units = scaled % factor_u;
    if zero_dec && frac_units == 0 {
        format!("{sign}{}", format_u128_commas(int_part))
    } else if decimals == 4 {
        let s = format!("{frac_units:04}");
        let trimmed = s.trim_end_matches('0');
        if trimmed.is_empty() {
            format!("{sign}{}", format_u128_commas(int_part))
        } else {
            format!("{sign}{}.{}", format_u128_commas(int_part), trimmed)
        }
    } else {
        format!("{sign}{}.{:02}", format_u128_commas(int_part), frac_units)
    }
}

pub fn currency_symbol(code: &str) -> &'static str {
    match code.to_ascii_uppercase().as_str() {
        "IDR" => "Rp ",
        "USD" | "SGD" | "AUD" => "$",
        "EUR" => "€",
        "GBP" => "£",
        "JPY" => "¥",
        "KRW" => "₩",
        "MYR" => "RM ",
        "SAR" => "SAR ",
        _ => "",
    }
}

fn format_u128_commas(n: u128) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

/// Detects natural currency conversion queries like `100 usd to idr` or `50 eur -> jpy`.
pub fn parse_currency_query(input: &str) -> Option<(f64, String, String)> {
    let lower = input.trim().to_ascii_lowercase();
    let cleaned = lower.replace("->", " to ").replace(" ke ", " to ");
    let parts: Vec<&str> = cleaned.split_whitespace().collect();
    if parts.len() == 4 && parts[2] == "to" {
        let amt = parts[0].replace(',', "").parse::<f64>().ok()?;
        if !amt.is_finite() || amt < 0.0 {
            return None;
        }
        let from = parts[1].to_ascii_uppercase();
        let to = parts[3].to_ascii_uppercase();
        if from.len() == 3 && to.len() == 3 && from.chars().all(|c| c.is_ascii_alphabetic()) && to.chars().all(|c| c.is_ascii_alphabetic()) {
            return Some((amt, from, to));
        }
    }
    None
}

#[derive(Debug, Clone)]
enum Token {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
}

fn tokenize(s: &str) -> Option<Vec<Token>> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let mut dot = c == '.';
            let mut buf = String::new();
            buf.push(c);
            i += 1;
            while i < chars.len() {
                let ch = chars[i];
                if ch.is_ascii_digit() {
                    buf.push(ch);
                    i += 1;
                } else if ch == '.' && !dot {
                    dot = true;
                    buf.push(ch);
                    i += 1;
                } else if ch == ',' && !dot && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit()) {
                    // Thousand separator inside digit run (e.g. 1,000 * 2)
                    i += 1;
                } else {
                    break;
                }
            }
            let num: f64 = buf.parse().ok()?;
            tokens.push(Token::Num(num));
            continue;
        }
        if c.is_ascii_alphabetic() {
            let start = i;
            i += 1;
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            let id: String = chars[start..i].iter().collect::<String>().to_ascii_lowercase();
            tokens.push(Token::Ident(id));
            continue;
        }
        match c {
            '+' => tokens.push(Token::Plus),
            '-' => tokens.push(Token::Minus),
            '*' | '×' => tokens.push(Token::Star),
            '/' | '÷' => tokens.push(Token::Slash),
            '%' => tokens.push(Token::Percent),
            '^' => tokens.push(Token::Caret),
            '(' => tokens.push(Token::LParen),
            ')' => tokens.push(Token::RParen),
            _ => return None,
        }
        i += 1;
    }
    Some(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn enter(&mut self) -> Option<()> {
        if self.depth >= MAX_PARSE_DEPTH {
            return None;
        }
        self.depth += 1;
        Some(())
    }

    fn parse_expr(&mut self) -> Option<f64> {
        self.enter()?;
        let res = (|| {
            let mut lhs = self.parse_term()?;
            while let Some(tok) = self.peek() {
                match tok {
                    Token::Plus => {
                        self.pos += 1;
                        lhs += self.parse_term()?;
                    }
                    Token::Minus => {
                        self.pos += 1;
                        lhs -= self.parse_term()?;
                    }
                    _ => break,
                }
            }
            Some(lhs)
        })();
        self.depth -= 1;
        res
    }

    fn parse_term(&mut self) -> Option<f64> {
        let mut lhs = self.parse_power()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Star => {
                    self.pos += 1;
                    lhs *= self.parse_power()?;
                }
                Token::Slash => {
                    self.pos += 1;
                    let rhs = self.parse_power()?;
                    if rhs == 0.0 {
                        return None;
                    }
                    lhs /= rhs;
                }
                _ => break,
            }
        }
        Some(lhs)
    }

    fn parse_power(&mut self) -> Option<f64> {
        self.enter()?;
        let res = (|| {
            let base = self.parse_unary()?;
            if let Some(Token::Caret) = self.peek() {
                self.pos += 1;
                let exp = self.parse_power()?;
                Some(base.powf(exp))
            } else {
                Some(base)
            }
        })();
        self.depth -= 1;
        res
    }

    fn parse_unary(&mut self) -> Option<f64> {
        self.enter()?;
        let res = match self.peek() {
            Some(Token::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.pos += 1;
                Some(-self.parse_unary()?)
            }
            _ => {
                let mut val = self.parse_primary()?;
                if let Some(Token::Percent) = self.peek() {
                    self.pos += 1;
                    val /= 100.0;
                }
                Some(val)
            }
        };
        self.depth -= 1;
        res
    }

    fn parse_primary(&mut self) -> Option<f64> {
        let tok = self.peek()?.clone();
        match tok {
            Token::Num(n) => {
                self.pos += 1;
                Some(n)
            }
            Token::LParen => {
                self.pos += 1;
                let v = self.parse_expr()?;
                if !matches!(self.peek(), Some(Token::RParen)) {
                    return None;
                }
                self.pos += 1;
                Some(v)
            }
            Token::Ident(ref name) => {
                self.pos += 1;
                match name.as_str() {
                    "pi" => Some(std::f64::consts::PI),
                    "e" => Some(std::f64::consts::E),
                    "sqrt" | "abs" | "sin" | "cos" | "tan" | "ln" | "log" => {
                        if !matches!(self.peek(), Some(Token::LParen)) {
                            return None;
                        }
                        self.pos += 1;
                        let arg = self.parse_expr()?;
                        if !matches!(self.peek(), Some(Token::RParen)) {
                            return None;
                        }
                        self.pos += 1;
                        match name.as_str() {
                            "sqrt" => if arg >= 0.0 { Some(arg.sqrt()) } else { None },
                            "abs" => Some(arg.abs()),
                            "sin" => Some(arg.to_radians().sin()),
                            "cos" => Some(arg.to_radians().cos()),
                            "tan" => Some(arg.to_radians().tan()),
                            "ln" => if arg > 0.0 { Some(arg.ln()) } else { None },
                            "log" => if arg > 0.0 { Some(arg.log10()) } else { None },
                            _ => None,
                        }
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_expressions() {
        assert_eq!(eval_math("125 * 4 ="), Some(500.0));
        assert_eq!(eval_math("1,000 * 2"), Some(2000.0));
        assert_eq!(eval_math("1,234,567.5 + 0.5"), Some(1_234_568.0));
        assert_eq!(eval_math("1 / 0"), None);
        assert_eq!(eval_math("1 / 10^-20"), Some(1e20));
        assert_eq!(eval_math("(10 + 5) * 2^3"), Some(120.0));
        assert_eq!(eval_math("sqrt(144) + 50%"), Some(12.5));
        assert_eq!(format_number(1500000.0), "1,500,000");
        assert_eq!(format_number(1836404.3348), "1,836,404.3348");
        assert_eq!(format_number(1.99999), "2");
        assert_eq!(format_number(123.99996), "124");
        assert_eq!(format_number(0.99999), "1");
        assert_eq!(format_number(-0.0000000000001), "0");
        assert!(format_number(2.0_f64.powi(100)).contains("e30"));
        assert_eq!(format_currency(1836404.3348, "IDR"), "1,836,404");
        assert_eq!(format_currency(125.5, "USD"), "125.50");
        assert_eq!(format_currency(1.999, "USD"), "2.00");
    }

    #[test]
    fn guards_against_deep_recursion_stack_overflow() {
        let deep_parens = format!("{}1{}", "(".repeat(400), ")".repeat(400));
        assert_eq!(eval_math(&deep_parens), None);
        let deep_unary = format!("{}1", "-".repeat(400));
        assert_eq!(eval_math(&deep_unary), None);
        let deep_pow = "2^".repeat(200) + "2";
        assert_eq!(eval_math(&deep_pow), None);
    }

    #[test]
    fn parses_currency_queries() {
        assert_eq!(
            parse_currency_query("100 usd to idr"),
            Some((100.0, "USD".into(), "IDR".into()))
        );
        assert_eq!(
            parse_currency_query("25 eur ke jpy"),
            Some((25.0, "EUR".into(), "JPY".into()))
        );
    }
}
