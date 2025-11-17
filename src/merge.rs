use serde_json::Value;

pub fn merge_values(into: &mut Value, from: Value) {
    match from {
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            *into = from
        }

        Value::Object(m) => {
            if let Value::Object(i) = into {
                for (k, v) in m {
                    if let Some(t) = i.get_mut(&k) {
                        merge_values(t, v);
                    } else {
                        i.insert(k, v);
                    }
                }
            } else {
                warn!("Overwriting object with value of a different type!");

                *into = Value::Object(m); // just overwrite in that case
            }
        }
    };
}
