use std::collections::HashMap;

use serde_json::{Value, json};

pub const TEXT_MAX: usize = 150;
pub const PARAGRAPH_MAX: usize = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Terms,
    Text,
    Paragraph,
    Choice,
}

impl Kind {
    pub fn of(f: &Value) -> Option<Self> {
        match f.get("field_type").and_then(Value::as_str)? {
            "TERMS" => Some(Self::Terms),
            "TEXT_INPUT" => Some(Self::Text),
            "PARAGRAPH" => Some(Self::Paragraph),
            "MULTIPLE_CHOICE" => Some(Self::Choice),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Text(String),
    Choice(usize),
    Agree(bool),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Form {
    pub version: String,
    pub description: String,
    pub fields: Vec<Value>,
}

pub fn parse_form(v: &Value) -> Form {
    Form {
        version: v.get("version").and_then(Value::as_str).unwrap_or_default().to_owned(),
        description: v.get("description").and_then(Value::as_str).unwrap_or_default().to_owned(),
        fields: v.get("form_fields").and_then(Value::as_array).map(|a| a.iter().filter(|f| Kind::of(f).is_some()).cloned().collect()).unwrap_or_default(),
    }
}

pub fn has_manual_fields(fields: &[Value]) -> bool {
    fields.iter().any(|f| Kind::of(f) != Some(Kind::Terms))
}

pub fn field_valid(f: &Value, a: Option<&Answer>) -> bool {
    let required = f.get("required").and_then(Value::as_bool).unwrap_or(false) || Kind::of(f) == Some(Kind::Terms);
    if !required {
        return true;
    }
    match (Kind::of(f), a) {
        (Some(Kind::Terms), Some(Answer::Agree(on))) => *on,
        (Some(Kind::Text | Kind::Paragraph), Some(Answer::Text(t))) => !t.trim().is_empty(),
        (Some(Kind::Choice), Some(Answer::Choice(i))) => f.get("choices").and_then(Value::as_array).is_some_and(|c| *i < c.len()),
        _ => false,
    }
}

pub fn invalid(fields: &[Value], answers: &HashMap<usize, Answer>) -> (bool, bool) {
    let mut any = false;
    let mut terms = false;
    for (i, f) in fields.iter().enumerate() {
        if !field_valid(f, answers.get(&i)) {
            any = true;
            terms |= Kind::of(f) == Some(Kind::Terms);
        }
    }
    (any, terms)
}

pub fn submit_body(form: &Form, answers: &HashMap<usize, Answer>) -> Value {
    let fields: Vec<Value> = form
        .fields
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let mut f = f.clone();
            let response = match answers.get(&i) {
                Some(Answer::Text(t)) => json!(t),
                Some(Answer::Choice(k)) => json!(k),
                Some(Answer::Agree(on)) => json!(on),
                None => Value::Null,
            };
            if let Some(o) = f.as_object_mut() {
                o.insert("response".into(), response);
            }
            f
        })
        .collect();
    json!({ "version": form.version, "form_fields": fields })
}
