use mongodb::bson::{Bson, Document, Regex, doc};
use serde_json::Value;

use crate::{MongoCrudError, MongoCrudMetadata, MongoCrudResult};

pub(crate) fn search(metadata: &MongoCrudMetadata, value: &Value) -> MongoCrudResult<Document> {
    let object = value
        .as_object()
        .ok_or_else(|| MongoCrudError::bad_request("Search must be an object"))?;
    let mut clauses = Vec::new();
    for (field, value) in object {
        match field.as_str() {
            "$and" | "$or" => {
                let terms = value
                    .as_array()
                    .filter(|terms| !terms.is_empty())
                    .ok_or_else(|| {
                        MongoCrudError::bad_request("A search group must be a non-empty array")
                    })?;
                let group = terms
                    .iter()
                    .map(|term| search(metadata, term))
                    .collect::<MongoCrudResult<Vec<_>>>()?;
                let group = group
                    .into_iter()
                    .filter(|term| !term.is_empty())
                    .collect::<Vec<_>>();
                if !group.is_empty() {
                    clauses.push(doc! { field: group });
                }
            }
            _ => {
                metadata.validate_field(field)?;
                if let Some(operators) = value.as_object() {
                    if operators.is_empty() {
                        return Err(MongoCrudError::bad_request(
                            "A field condition must contain an operator",
                        ));
                    }
                    for (operator, operand) in operators {
                        clauses.push(predicate(metadata, field, operator, operand)?);
                    }
                } else {
                    clauses.push(predicate(metadata, field, "$eq", value)?);
                }
            }
        }
    }
    Ok(and(clauses))
}

pub(crate) fn and(mut filters: Vec<Document>) -> Document {
    filters.retain(|filter| !filter.is_empty());
    match filters.len() {
        0 => Document::new(),
        1 => filters.pop().unwrap_or_default(),
        _ => doc! { "$and": filters },
    }
}

fn predicate(
    metadata: &MongoCrudMetadata,
    field: &str,
    operator: &str,
    value: &Value,
) -> MongoCrudResult<Document> {
    let operator = operator.trim_start_matches('$');
    let case_insensitive = operator.ends_with('L');
    let operator = operator.strip_suffix('L').unwrap_or(operator);
    let bson = |value: &Value| metadata.value(field, value);
    let list = || {
        value
            .as_array()
            .filter(|values| !values.is_empty())
            .ok_or_else(|| MongoCrudError::bad_request(format!("Invalid array for '{field}'")))
    };
    let regex = |value: &Value, before: &str, after: &str| {
        let value = value
            .as_str()
            .ok_or_else(|| MongoCrudError::bad_request(format!("Invalid string for '{field}'")))?;
        Ok(Bson::RegularExpression(Regex {
            pattern: format!("{before}{}{after}", regex::escape(value)),
            options: if case_insensitive {
                "i".to_owned()
            } else {
                String::new()
            },
        }))
    };
    let condition = match (operator, case_insensitive) {
        ("eq", true) => doc! { "$regex": regex(value, "^", "$")? },
        ("ne", true) => doc! { "$not": regex(value, "^", "$")? },
        ("eq" | "ne" | "gt" | "lt" | "gte" | "lte", false) => {
            doc! { format!("${operator}"): bson(value)? }
        }
        ("starts", _) => doc! { "$regex": regex(value, "^", "")? },
        ("ends", _) => doc! { "$regex": regex(value, "", "$")? },
        ("cont", _) => doc! { "$regex": regex(value, "", "")? },
        ("excl", _) => doc! { "$not": regex(value, "", "")? },
        ("in" | "notin", _) => {
            let values = list()?
                .iter()
                .map(|value| {
                    if case_insensitive {
                        regex(value, "^", "$")
                    } else {
                        bson(value)
                    }
                })
                .collect::<MongoCrudResult<Vec<_>>>()?;
            let operator = if operator == "in" { "$in" } else { "$nin" };
            doc! { operator: values }
        }
        ("isnull", false) => doc! { "$eq": Bson::Null },
        ("notnull", false) => doc! { "$ne": Bson::Null, "$exists": true },
        ("between", false) => match list()?.as_slice() {
            [from, to] => doc! { "$gte": bson(from)?, "$lte": bson(to)? },
            _ => return Err(MongoCrudError::bad_request("Between requires two values")),
        },
        _ => {
            return Err(MongoCrudError::bad_request(format!(
                "Invalid filter operator '{operator}'"
            )));
        }
    };
    Ok(doc! { field: condition })
}
