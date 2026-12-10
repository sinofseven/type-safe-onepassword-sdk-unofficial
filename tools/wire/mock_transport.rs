use serde_json::{Value, json};

pub(crate) struct DesktopTransport;

impl DesktopTransport {
    pub(crate) fn load() -> crate::Result<Self> {
        Ok(Self)
    }

    pub(crate) fn call(&self, account: &str, kind: &str, payload: &[u8]) -> crate::Result<Vec<u8>> {
        match kind {
            "init_client" => Ok(b"1".to_vec()),
            "release_client" => Ok(Vec::new()),
            "invoke" => {
                let index: usize = account.strip_prefix("fixture-").unwrap().parse().unwrap();
                let fixtures: Vec<Value> = serde_json::from_str(include_str!("go.json")).unwrap();
                let case = &fixtures[index];
                let request: Value = serde_json::from_slice(payload).unwrap();
                assert_eq!(
                    request,
                    json!({
                        "invocation": {
                            "clientId": 1,
                            "parameters": {
                                "name": case["method"],
                                "parameters": case["request"],
                            }
                        }
                    }),
                    "{} / {}",
                    case["method"],
                    case["case"]
                );
                Ok(serde_json::to_vec(&case["response"]).unwrap())
            }
            _ => panic!("unexpected transport call: {kind}"),
        }
    }
}
