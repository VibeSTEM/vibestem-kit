//! 数据文档的规范格式；声明顺序与 TS 的索引顺序相互独立。
//
// SPDX-License-Identifier: Apache-2.0
// 署名：Yuki Lu

use std::collections::HashSet;
use std::fmt::Write;

use crate::{
    DEFAULT_CONTEXT, Diagnostics, Document, Kind, Message, Status, ValueType,
    parse_with_default_context,
};

/// 解析并校验源码后，输出规范格式；错误原样返回。
pub fn format_source(source: &str) -> Result<String, Diagnostics> {
    format_source_with_default_context(source, DEFAULT_CONTEXT)
}

/// 按调用方提供的默认上下文解析源码后，输出规范格式；错误原样返回。
pub fn format_source_with_default_context(
    source: &str,
    default_context: &str,
) -> Result<String, Diagnostics> {
    let document = parse_with_default_context(source, default_context)?;
    Ok(format_document(&document))
}

/// 格式化已校验文档，保留声明顺序和注释；不重新校验手工构造的 AST。
pub fn format_document(document: &Document) -> String {
    let estimated_bytes = 96
        + document.comments.len() * 48
        + document.messages.len() * 128
        + document.values.len() * 48;
    let mut out = String::with_capacity(estimated_bytes);
    let _ = writeln!(out, "version: {}", document.version);
    out.push_str("kind: ");
    out.push_str(kind_name(document.kind));
    out.push('\n');
    if let Some(catalog) = document.catalog.as_deref() {
        out.push_str("catalog: ");
        out.push_str(catalog);
        out.push('\n');
    }
    if let Some(language) = document.language.as_deref() {
        out.push_str("language: ");
        out.push_str(language);
        out.push('\n');
    }
    if document.kind == Kind::Language {
        out.push_str("sourcelanguage: ");
        out.push_str(&document.source_language);
        out.push('\n');
    }
    out.push('\n');
    if !document.comments.is_empty() {
        for comment in &document.comments {
            out.push_str(comment);
            out.push('\n');
        }
        out.push('\n');
    }

    match document.kind {
        Kind::Language => format_messages(document, &mut out),
        Kind::Theme | Kind::Variables => format_values(document, &mut out),
    }

    while out.ends_with("\n\n") {
        out.pop();
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Language => "language",
        Kind::Theme => "theme",
        Kind::Variables => "variables",
    }
}

fn format_messages(document: &Document, out: &mut String) {
    let messages = ordered_messages(document);
    let mut context: Option<&str> = None;
    for message in messages {
        if context != Some(message.context.as_str()) {
            ensure_blank(out);
            out.push('[');
            out.push_str(&message.context);
            out.push_str("]\n");
            context = Some(message.context.as_str());
        } else {
            ensure_blank(out);
        }
        write_key(out, &message.id);
        out.push_str(":\n  src: ");
        write_scalar(out, &message.source);
        out.push('\n');
        if let Some(old_source) = message.old_source.as_deref() {
            out.push_str("  oldsrc: ");
            write_scalar(out, old_source);
            out.push('\n');
        }
        if message.numerus {
            out.push_str("  numerus: true\n");
        }
        let translation = document
            .language
            .as_ref()
            .and_then(|locale| message.translations.get(locale))
            .or_else(|| message.translations.values().next());
        if let Some(translation) = translation {
            if message.numerus {
                if translation.forms.is_empty() {
                    out.push_str("  tr: \"\"\n");
                } else {
                    out.push_str("  tr: [");
                    for (index, form) in translation.forms.iter().enumerate() {
                        if index > 0 {
                            out.push_str(", ");
                        }
                        write_quoted(out, form);
                    }
                    out.push_str("]\n");
                }
            } else {
                out.push_str("  tr: ");
                match translation.forms.first() {
                    Some(form) => write_translation_scalar(out, form),
                    None => out.push_str("\"\""),
                }
                out.push('\n');
            }
        }
        if let Some(status) = message.status {
            out.push_str("  st: ");
            out.push_str(status_name(status));
            out.push('\n');
        }
        if let Some(comment) = message.comment.as_deref() {
            out.push_str("  comment: ");
            write_scalar(out, comment);
            out.push('\n');
        }
        if let Some(extra) = message.extra.as_deref() {
            out.push_str("  extra: ");
            write_scalar(out, extra);
            out.push('\n');
        }
    }
}

fn format_values(document: &Document, out: &mut String) {
    out.push_str("values:\n");
    for value in &document.values {
        out.push_str("  ");
        out.push_str(&value.name);
        out.push_str(": ");
        out.push_str(value_type_name(&value.value_type));
        out.push_str(" = ");
        out.push_str(&value.expression);
        out.push('\n');
    }
}

fn ordered_messages(document: &Document) -> Vec<&Message> {
    let mut result = Vec::with_capacity(document.messages.len());
    let mut seen: HashSet<&str> = HashSet::with_capacity(document.messages.len());
    for key in &document.message_order {
        if let Some(message) = document.messages.get(key)
            && seen.insert(key.as_str())
        {
            result.push(message);
        }
    }
    if result.len() < document.messages.len() {
        for (key, message) in &document.messages {
            if seen.insert(key.as_str()) {
                result.push(message);
            }
        }
    }
    result
}

fn ensure_blank(out: &mut String) {
    if !out.is_empty() && !out.ends_with("\n\n") {
        out.push('\n');
    }
}

fn write_key(out: &mut String, key: &str) {
    if is_bare_key(key) {
        out.push_str(key);
    } else {
        write_quoted(out, key);
    }
}

fn is_bare_key(value: &str) -> bool {
    value.split('.').all(|part| {
        let mut bytes = part.bytes();
        bytes
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic())
            && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    })
}

fn write_scalar(out: &mut String, value: &str) {
    let bytes = value.as_bytes();
    let needs_quote = bytes.is_empty()
        || matches!(bytes[0], b' ' | b'\t')
        || matches!(bytes[bytes.len() - 1], b' ' | b'\t')
        || bytes
            .iter()
            .any(|byte| matches!(byte, b'\\' | b'"' | b'\n' | b'\r' | b'\t'));
    if needs_quote {
        write_quoted(out, value);
    } else {
        out.push_str(value);
    }
}

fn write_translation_scalar(out: &mut String, value: &str) {
    if value.starts_with('[') {
        write_quoted(out, value);
    } else {
        write_scalar(out, value);
    }
}

fn write_quoted(out: &mut String, value: &str) {
    out.push('"');
    let mut start = 0;
    for (index, byte) in value.bytes().enumerate() {
        let escape = match byte {
            b'\\' => "\\\\",
            b'"' => "\\\"",
            b'\n' => "\\n",
            b'\r' => "\\r",
            b'\t' => "\\t",
            _ => continue,
        };
        if start < index {
            out.push_str(&value[start..index]);
        }
        out.push_str(escape);
        start = index + 1;
    }
    if start < value.len() {
        out.push_str(&value[start..]);
    }
    out.push('"');
}

fn status_name(status: Status) -> &'static str {
    match status {
        Status::Finished => "finished",
        Status::Unfinished => "unfinished",
        Status::Vanished => "vanished",
    }
}

fn value_type_name(value_type: &ValueType) -> &'static str {
    match value_type {
        ValueType::Bool => "bool",
        ValueType::Int => "int",
        ValueType::Real => "real",
        ValueType::String => "string",
        ValueType::Resource => "resource",
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::format_document;
    use crate::{Document, Kind, Message, Translation};

    #[test]
    fn unmatched_locale_uses_first_translation_and_formats_empty_scalar() {
        let message = Message {
            context: "App".to_owned(),
            id: "empty".to_owned(),
            source: "Source".to_owned(),
            old_source: None,
            translations: BTreeMap::from([("en".to_owned(), Translation { forms: vec![] })]),
            status: None,
            comment: None,
            extra: None,
            numerus: false,
        };
        let document = Document {
            version: 1,
            kind: Kind::Language,
            catalog: None,
            language: Some("fr".to_owned()),
            source_language: "en".to_owned(),
            messages: BTreeMap::from([("App\u{1f}empty".to_owned(), message)]),
            message_order: vec!["App\u{1f}empty".to_owned()],
            comments: vec![],
            values: vec![],
        };

        assert!(format_document(&document).contains("  tr: \"\"\n"));
    }

    #[test]
    fn missing_message_order_entries_are_appended_once_in_key_order() {
        let message = |id: &str, source: &str| Message {
            context: "App".to_owned(),
            id: id.to_owned(),
            source: source.to_owned(),
            old_source: None,
            translations: BTreeMap::new(),
            status: None,
            comment: None,
            extra: None,
            numerus: false,
        };
        let declared_key = "App\u{1f}z-declared".to_owned();
        let first_fallback_key = "App\u{1f}a-fallback".to_owned();
        let second_fallback_key = "App\u{1f}m-fallback".to_owned();
        let document = Document {
            version: 1,
            kind: Kind::Language,
            catalog: Some("app".to_owned()),
            language: Some("en".to_owned()),
            source_language: "en".to_owned(),
            messages: BTreeMap::from([
                (
                    second_fallback_key.clone(),
                    message("m-fallback", "Fallback M"),
                ),
                (declared_key.clone(), message("z-declared", "Declared")),
                (
                    first_fallback_key.clone(),
                    message("a-fallback", "Fallback A"),
                ),
            ]),
            message_order: vec![declared_key.clone(), declared_key, "missing".to_owned()],
            comments: vec!["// generated".to_owned()],
            values: vec![],
        };

        let formatted = format_document(&document);
        let Some(declared) = formatted.find("  src: Declared\n") else {
            panic!("declared source was not emitted: {formatted}");
        };
        let Some(first_fallback) = formatted.find("  src: Fallback A\n") else {
            panic!("first fallback source was not emitted: {formatted}");
        };
        let Some(second_fallback) = formatted.find("  src: Fallback M\n") else {
            panic!("second fallback source was not emitted: {formatted}");
        };
        assert!(
            declared < first_fallback && first_fallback < second_fallback,
            "{formatted}"
        );
        assert_eq!(formatted.matches("z-declared:\n").count(), 1);
        assert_eq!(formatted.matches("a-fallback:\n").count(), 1);
        assert_eq!(formatted.matches("m-fallback:\n").count(), 1);
        assert!(formatted.starts_with(
            "version: 1\nkind: language\ncatalog: app\nlanguage: en\nsourcelanguage: en\n\n// generated\n"
        ));
    }
}
