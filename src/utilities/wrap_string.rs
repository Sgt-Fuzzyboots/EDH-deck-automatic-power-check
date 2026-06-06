use std::fmt;
use std::ops::Deref;

//Wrapped Sting to customise URL string with API expectations front and back
pub struct WrappedString(String);

impl WrappedString {
    pub fn new(core: impl Into<String>, pre: &str, post: &str) -> Self {
        let core = core.into();
        let mut s = String::with_capacity(pre.len() + core.len() + post.len());
        s.push_str(pre);
        s.push_str(&core);
        s.push_str(post);
        WrappedString(s)
    }

    pub fn inner(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for WrappedString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Deref for WrappedString {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<WrappedString> for String {
    fn from(w: WrappedString) -> Self {
        w.0
    }
}