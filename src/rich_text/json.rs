use std::collections::BTreeMap;

pub(super) type Object = BTreeMap<String, Json>;

// The crate has no direct JSON dependency. Keep decoding private and bounded;
// the public input remains the Lexical editor-state string.
pub(super) enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Self>),
    Object(Object),
}

impl Json {
    pub(super) fn object(&self) -> Option<&Object> {
        match self {
            Self::Object(value) => Some(value),
            _ => None,
        }
    }

    pub(super) fn array(&self) -> Option<&[Self]> {
        match self {
            Self::Array(value) => Some(value),
            _ => None,
        }
    }

    pub(super) fn string(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub(super) fn integer(&self) -> Option<i32> {
        match self {
            Self::Number(value)
                if value.fract() == 0.0
                    && *value >= i32::MIN.into()
                    && *value <= i32::MAX.into() =>
            {
                Some(*value as i32)
            }
            _ => None,
        }
    }
}

pub(super) fn parse(input: &str) -> Option<Json> {
    let mut decoder = Decoder(input);
    let value = decoder.value(0)?;
    decoder.space();
    decoder.0.is_empty().then_some(value)
}

struct Decoder<'a>(&'a str);

impl Decoder<'_> {
    fn value(&mut self, depth: usize) -> Option<Json> {
        // Each Lexical element uses two levels (object and children array).
        if depth >= 128 {
            return None;
        }
        self.space();
        match self.peek()? {
            b'"' => self.string().map(Json::String),
            b'{' => self.object(depth + 1).map(Json::Object),
            b'[' => self.array(depth + 1).map(Json::Array),
            b't' => self.take("true").then_some(Json::Bool(true)),
            b'f' => self.take("false").then_some(Json::Bool(false)),
            b'n' => self.take("null").then_some(Json::Null),
            b'-' | b'0'..=b'9' => self.number().map(Json::Number),
            _ => None,
        }
    }

    fn object(&mut self, depth: usize) -> Option<Object> {
        let mut fields = Object::new();
        self.take("{");
        self.space();
        if self.take("}") {
            return Some(fields);
        }
        loop {
            self.space();
            let key = self.string()?;
            self.space();
            if !self.take(":") {
                return None;
            }
            fields.insert(key, self.value(depth)?);
            self.space();
            if self.take("}") {
                return Some(fields);
            }
            if !self.take(",") {
                return None;
            }
        }
    }

    fn array(&mut self, depth: usize) -> Option<Vec<Json>> {
        let mut items = Vec::new();
        self.take("[");
        self.space();
        if self.take("]") {
            return Some(items);
        }
        loop {
            items.push(self.value(depth)?);
            self.space();
            if self.take("]") {
                return Some(items);
            }
            if !self.take(",") {
                return None;
            }
        }
    }

    fn string(&mut self) -> Option<String> {
        if !self.take("\"") {
            return None;
        }
        let mut output = String::new();
        loop {
            let end = self
                .0
                .bytes()
                .position(|b| matches!(b, 0..=31 | b'"' | b'\\'))?;
            output.push_str(&self.0[..end]);
            self.0 = &self.0[end..];
            if self.take("\"") {
                return Some(output);
            }
            if !self.take("\\") {
                return None;
            }
            let escape = self.0.chars().next()?;
            self.0 = &self.0[escape.len_utf8()..];
            output.push(match escape {
                '"' | '\\' | '/' => escape,
                'b' => '\x08',
                'f' => '\x0c',
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                'u' => self.unicode()?,
                _ => return None,
            });
        }
    }

    fn unicode(&mut self) -> Option<char> {
        let first = self.hex_quad()?;
        if (0xd800..=0xdbff).contains(&first) {
            let rest = self.0;
            if self.take("\\u") {
                let second = self.hex_quad()?;
                if (0xdc00..=0xdfff).contains(&second) {
                    return char::from_u32(0x10000 + ((first - 0xd800) << 10) + second - 0xdc00);
                }
                self.0 = rest;
            }
        }
        // JS strings may contain lone surrogates. Rust text needs scalar values.
        Some(char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER))
    }

    fn hex_quad(&mut self) -> Option<u32> {
        let digits = self.0.get(..4)?;
        if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        self.0 = &self.0[4..];
        u32::from_str_radix(digits, 16).ok()
    }

    fn number(&mut self) -> Option<f64> {
        let start = self.0;
        self.take("-");
        if !self.take("0") && !self.digits() {
            return None;
        }
        if self.take(".") && !self.digits() {
            return None;
        }
        if self.take("e") || self.take("E") {
            if !self.take("+") {
                self.take("-");
            }
            if !self.digits() {
                return None;
            }
        }
        start[..start.len() - self.0.len()].parse().ok()
    }

    fn digits(&mut self) -> bool {
        let len = self.0.bytes().take_while(u8::is_ascii_digit).count();
        self.0 = &self.0[len..];
        len > 0
    }

    fn space(&mut self) {
        self.0 = self.0.trim_start_matches([' ', '\t', '\r', '\n']);
    }

    fn peek(&self) -> Option<u8> {
        self.0.as_bytes().first().copied()
    }

    fn take(&mut self, token: &str) -> bool {
        if let Some(rest) = self.0.strip_prefix(token) {
            self.0 = rest;
            true
        } else {
            false
        }
    }
}
