use crate::core::{Id, Invocation, State, datatype::DataType, method::Method};
use ahash::AHashMap;
use serde::{Deserialize, Deserializer};
use std::marker::PhantomData;

#[derive(Debug, Clone, PartialEq, Eq)]
struct MethodCallErrorRaw {
    args: serde_json::Map<String, serde_json::Value>,
    call_id: Id,
}

impl From<(serde_json::Value, &str)> for MethodCallErrorRaw {
    fn from(raw_err: (serde_json::Value, &str)) -> Self {
        let serde_json::Value::Object(args) = raw_err.0 else {
            unreachable!()
        };

        Self {
            args,
            call_id: raw_err.1.into(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct MethodCallError<D: DataType, M: Method> {
    args: serde_json::Map<String, serde_json::Value>,
    call_id: Id,

    _datatype: PhantomData<D>,
    _method: PhantomData<M>,
}

impl<D: DataType, M: Method> From<MethodCallErrorRaw> for MethodCallError<D, M> {
    fn from(err: MethodCallErrorRaw) -> Self {
        Self {
            args: err.args,
            call_id: err.call_id,
            _datatype: PhantomData,
            _method: PhantomData,
        }
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Response {
    #[serde(deserialize_with = "deserialize_method_responses")]
    method_responses: Vec<Result<Invocation, MethodCallErrorRaw>>,
    created_ids: Option<AHashMap<Id, Id>>,
    session_state: State,
}

impl Response {
    pub fn pop<D, M>(&mut self) -> Option<Result<MethodResponse<D, M>, MethodCallError<D, M>>>
    where
        D: DataType,
        M: Method,
    {
        self.method_responses
            .pop()
            .map(|response| response.map(Into::into).map_err(Into::into))
    }
}

pub struct MethodResponse<D: DataType, M: Method> {
    pub(crate) args: serde_json::Map<String, serde_json::Value>,

    _datatype: PhantomData<D>,
    _method: PhantomData<M>,
}

impl<D: DataType, M: Method> From<Invocation> for MethodResponse<D, M> {
    fn from(value: Invocation) -> Self {
        Self {
            args: value.args,

            _datatype: PhantomData,
            _method: PhantomData,
        }
    }
}

fn deserialize_method_responses<'de, D>(
    d: D,
) -> Result<Vec<Result<Invocation, MethodCallErrorRaw>>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Vec::<(String, serde_json::Map<String, serde_json::Value>, Id)>::deserialize(d)?;
    raw.into_iter()
        .map(|(method_name, args, call_id)| {
            if method_name == "error" {
                Ok(Err(MethodCallErrorRaw { args, call_id }))
            } else {
                Ok(Ok(Invocation {
                    method_name,
                    args,
                    call_id,
                }))
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::core::responses::Response;
    use serde_json::json;

    // Example from https://jmap.io/spec/rfc8620/#section-3.4.1
    #[test]
    fn example_response() {
        let response_string = r#"
             {
  "methodResponses": [
    [ "method1", {
      "arg1": 3,
      "arg2": "foo"
    }, "c1" ],
    [ "method2", {
      "isBlah": true
    }, "c2" ],
    [ "anotherResponseFromMethod2", {
      "data": 10,
      "yetmoredata": "Hello"
    }, "c2"],
    [ "error", {
      "type":"unknownMethod"
    }, "c3" ]
  ],
  "sessionState": "75128aab4b1b"
}
         "#;

        let response: Response = serde_json::from_str(response_string).unwrap();

        assert_eq!(
            response.method_responses,
            vec![
                Ok((
                    "method1",
                    json!({
                        "arg1": 3,
                        "arg2": "foo"
                    }),
                    "c1".into()
                )
                    .into()),
                Ok((
                    "method2",
                    json!({
                        "isBlah": true
                    }),
                    "c2"
                )
                    .into()),
                Ok((
                    "anotherResponseFromMethod2",
                    json!({
                        "data": 10,
                        "yetmoredata": "Hello"
                    }),
                    "c2"
                )
                    .into()),
                Err((
                    json!({
                        "type": "unknownMethod"
                    }),
                    "c3"
                )
                    .into())
            ]
        );
        assert_eq!(response.created_ids, None);
        assert_eq!(response.session_state, "75128aab4b1b".into());
    }
}
