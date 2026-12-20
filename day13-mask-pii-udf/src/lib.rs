//! Day 13: mask personal data with your own SQL functions.
//!
//! Two plain Rust functions do the masking ([`mask_email`], [`mask_phone`]). [`StringMask`] wraps
//! either one in Krishiv's [`ScalarUdf`] trait, so the engine can call it from SQL and from the
//! DataFrame API.

use std::sync::Arc;

use arrow_cast::cast;
use krishiv::arrow::array::cast::AsArray;
use krishiv::arrow::array::{Array, ArrayRef, StringArray};
use krishiv::arrow::datatypes::DataType as ArrowType;
use krishiv::{
    ArgField, DataType, InvokeContext, ReturnField, ScalarUdf, Session, Signature, UdfArg,
    UdfError, UdfInputType,
};

/// Masks an email address: keeps the first letter and the domain.
///
/// `priya.sharma@example.com` becomes `p***@example.com`. A one-letter name becomes `*`, and
/// anything that is not `name@domain` becomes `***`, so nothing leaks by accident.
#[must_use]
pub fn mask_email(email: &str) -> String {
    let email = email.trim().to_lowercase();
    match email.rsplit_once('@') {
        Some((name, domain)) if !name.is_empty() && !domain.is_empty() => {
            let mut letters = name.chars();
            let first = letters.next().unwrap_or('*');
            if letters.next().is_none() {
                format!("*@{domain}")
            } else {
                format!("{first}***@{domain}")
            }
        }
        _ => "***".to_owned(),
    }
}

/// Masks a phone number: keeps its last four digits and its punctuation.
///
/// `(212) 555-0123` becomes `(***) ***-0123`. Fewer than seven digits is not a phone number, so it
/// becomes `***`.
#[must_use]
pub fn mask_phone(phone: &str) -> String {
    let phone = phone.trim();
    let digits = phone.chars().filter(char::is_ascii_digit).count();
    if digits < 7 {
        return "***".to_owned();
    }
    let mut seen = 0;
    phone
        .chars()
        .map(|c| {
            if !c.is_ascii_digit() {
                return c;
            }
            seen += 1;
            if seen > digits - 4 { c } else { '*' }
        })
        .collect()
}

/// A SQL function that applies a plain `&str -> String` function to every value of a string column.
#[derive(Debug)]
pub struct StringMask {
    name: &'static str,
    mask: fn(&str) -> String,
    signature: Signature,
}

impl StringMask {
    /// A function called `name` in SQL that runs `mask` on every value.
    #[must_use]
    pub fn new(name: &'static str, mask: fn(&str) -> String) -> Self {
        let signature = Signature::Exact(vec![UdfInputType::Exact(DataType::String)]);
        Self {
            name,
            mask,
            signature,
        }
    }
}

impl ScalarUdf for StringMask {
    fn name(&self) -> &str {
        self.name
    }

    // Bump this whenever the masking rule changes.
    fn version(&self) -> u32 {
        1
    }

    fn signature(&self) -> &Signature {
        &self.signature
    }

    fn return_field(&self, args: &[ArgField]) -> Result<ReturnField, UdfError> {
        let nullable = args.first().is_none_or(|arg| arg.nullable);
        Ok(ReturnField {
            data_type: DataType::String,
            nullable,
        })
    }

    fn invoke(
        &self,
        args: &[UdfArg<'_>],
        rows: usize,
        _ctx: &InvokeContext,
    ) -> Result<ArrayRef, UdfError> {
        let [arg] = args else {
            return Err(UdfError::new("expects exactly one argument"));
        };
        // Strings can arrive as Utf8, LargeUtf8 or Utf8View: turn them into plain Utf8 first.
        let input =
            cast(&arg.array(), &ArrowType::Utf8).map_err(|e| UdfError::new(e.to_string()))?;
        let input = input.as_string::<i32>();
        // A literal argument arrives as one value that stands for every row.
        let masked: StringArray = (0..rows)
            .map(|row| if input.len() == 1 { 0 } else { row })
            .map(|i| input.is_valid(i).then(|| (self.mask)(input.value(i))))
            .collect();
        Ok(Arc::new(masked))
    }
}

/// Registers `mask_email` and `mask_phone` on `session`.
///
/// # Errors
/// When the session refuses a function (for example a read-only session).
pub fn register_masks(session: &Session) -> krishiv::Result<()> {
    session.register_udf(StringMask::new("mask_email", mask_email))?;
    session.register_udf(StringMask::new("mask_phone", mask_phone))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emails_keep_the_first_letter_and_the_domain() {
        assert_eq!(mask_email("priya.sharma@example.com"), "p***@example.com");
        assert_eq!(mask_email("  Rahul.Patel@EXAMPLE.ORG "), "r***@example.org");
    }

    #[test]
    fn tricky_emails_never_leak() {
        assert_eq!(mask_email("a@example.net"), "*@example.net");
        assert_eq!(mask_email("not-an-email"), "***");
        assert_eq!(mask_email("@example.com"), "***");
        assert_eq!(mask_email("dev@"), "***");
        assert_eq!(mask_email(""), "***");
        assert_eq!(mask_email("élodie.martin@example.org"), "é***@example.org");
        assert_eq!(mask_email("odd@name@example.com"), "o***@example.com");
    }

    #[test]
    fn phones_keep_the_last_four_digits() {
        assert_eq!(mask_phone("(212) 555-0123"), "(***) ***-0123");
        assert_eq!(mask_phone("+1 415 555 0177"), "+* *** *** 0177");
        assert_eq!(mask_phone("555"), "***");
        assert_eq!(mask_phone(""), "***");
    }
}
