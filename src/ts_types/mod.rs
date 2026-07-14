#![allow(dead_code)]

pub mod checker;
pub mod printer;
pub mod types;

use types::Type;

/// Infer a TypeScript type from a literal value string.
/// Handles numbers, strings, booleans, null, arrays, and objects.
/// Strips trailing semicolons and trims whitespace.
pub fn infer_type_from_value(val: &str) -> Option<Type> {
    let val = val.trim().trim_end_matches(';').trim();
    if val.is_empty() {
        return None;
    }
    // boolean literals
    if val == "true" {
        return Some(Type::Boolean);
    }
    if val == "false" {
        return Some(Type::Boolean);
    }
    if val == "null" {
        return Some(Type::Null);
    }
    if val == "undefined" {
        return Some(Type::Undefined);
    }
    // number
    if val.parse::<f64>().is_ok() {
        return Some(Type::Number);
    }
    // string
    if (val.starts_with('"') && val.ends_with('"'))
        || (val.starts_with('\'') && val.ends_with('\''))
    {
        return Some(Type::String);
    }
    if val.starts_with('[') {
        let inner = val.trim_start_matches('[').trim_end_matches(']').trim();
        if inner.is_empty() {
            return Some(Type::Array(Box::new(Type::Any)));
        }
        // Try to infer type from the first element only
        let first = inner.split(',').next().unwrap_or("").trim();
        if let Some(elem_type) = infer_type_from_value(first) {
            return Some(Type::Array(Box::new(elem_type)));
        }
        return Some(Type::Array(Box::new(Type::Any)));
    }
    if val.starts_with('{') {
        return Some(Type::Object(Default::default()));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ts_types::printer::print_type;

    #[test]
    fn test_infer_number() {
        let t = infer_type_from_value("20").unwrap();
        assert!(matches!(t, Type::Number));
        assert_eq!(print_type(&t), "number");
    }

    #[test]
    fn test_infer_number_with_semicolon() {
        let t = infer_type_from_value("20;").unwrap();
        assert!(matches!(t, Type::Number));
    }

    #[test]
    fn test_infer_number_trailing() {
        let t = infer_type_from_value(" 20; ").unwrap();
        assert!(matches!(t, Type::Number));
    }

    #[test]
    fn test_infer_string_double() {
        let t = infer_type_from_value("\"hello\"").unwrap();
        assert!(matches!(t, Type::String));
    }

    #[test]
    fn test_infer_string_single() {
        let t = infer_type_from_value("'world'").unwrap();
        assert!(matches!(t, Type::String));
    }

    #[test]
    fn test_infer_string_with_semicolon() {
        let t = infer_type_from_value("\"hello\";").unwrap();
        assert!(matches!(t, Type::String));
    }

    #[test]
    fn test_infer_boolean_true() {
        let t = infer_type_from_value("true").unwrap();
        assert!(matches!(t, Type::Boolean));
    }

    #[test]
    fn test_infer_boolean_false() {
        let t = infer_type_from_value("false").unwrap();
        assert!(matches!(t, Type::Boolean));
    }

    #[test]
    fn test_infer_null() {
        let t = infer_type_from_value("null").unwrap();
        assert!(matches!(t, Type::Null));
    }

    #[test]
    fn test_infer_undefined() {
        let t = infer_type_from_value("undefined").unwrap();
        assert!(matches!(t, Type::Undefined));
    }

    #[test]
    fn test_infer_array_numbers() {
        let t = infer_type_from_value("[1, 2, 3]").unwrap();
        assert!(matches!(&t, Type::Array(e) if matches!(e.as_ref(), Type::Number)));
        assert_eq!(print_type(&t), "number[]");
    }

    #[test]
    fn test_infer_array_strings() {
        let t = infer_type_from_value("[\"a\", \"b\"]").unwrap();
        assert!(matches!(&t, Type::Array(e) if matches!(e.as_ref(), Type::String)));
        assert_eq!(print_type(&t), "string[]");
    }

    #[test]
    fn test_infer_array_empty() {
        let t = infer_type_from_value("[]").unwrap();
        assert!(matches!(&t, Type::Array(e) if matches!(e.as_ref(), Type::Any)));
        assert_eq!(print_type(&t), "any[]");
    }

    #[test]
    fn test_infer_object() {
        let t = infer_type_from_value("{}").unwrap();
        assert!(matches!(t, Type::Object(_)));
        assert_eq!(print_type(&t), "{}");
    }

    #[test]
    fn test_infer_empty() {
        assert!(infer_type_from_value("").is_none());
    }

    #[test]
    fn test_infer_garbage() {
        assert!(infer_type_from_value("foobar").is_none());
    }

    #[test]
    fn test_print_type_primitives() {
        assert_eq!(print_type(&Type::Number), "number");
        assert_eq!(print_type(&Type::String), "string");
        assert_eq!(print_type(&Type::Boolean), "boolean");
        assert_eq!(print_type(&Type::Null), "null");
        assert_eq!(print_type(&Type::Undefined), "undefined");
        assert_eq!(print_type(&Type::Any), "any");
    }
}
