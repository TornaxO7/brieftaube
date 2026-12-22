mod echo;

pub use echo::*;

use crate::core::{Id, Invocation, State};
use ahash::AHashMap;
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct MethodCallError((serde_json::Value, Id));

impl From<(serde_json::Value, &str)> for MethodCallError {
    fn from(err: (serde_json::Value, &str)) -> Self {
        Self((err.0, err.1.into()))
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Response {
    #[serde(deserialize_with = "deserialize_method_responses")]
    method_responses: Vec<Result<Invocation, MethodCallError>>,
    created_ids: Option<AHashMap<Id, Id>>,
    session_state: State,
}

impl Response {
    pub fn pop<T: MethodResponse>(&mut self) -> Option<Result<T, MethodCallError>> {
        self.method_responses
            .pop()
            .map(|response_call| response_call.map(|method_response| method_response.into()))
    }
}

pub trait MethodResponse: From<Invocation> {}

fn deserialize_method_responses<'de, D>(
    d: D,
) -> Result<Vec<Result<Invocation, MethodCallError>>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Vec::<(String, serde_json::Value, Id)>::deserialize(d)?;
    raw.into_iter()
        .map(|(name, args, id)| {
            if name == "error" {
                Ok(Err(MethodCallError((args, id))))
            } else {
                Ok(Ok(Invocation((name, args, id))))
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
