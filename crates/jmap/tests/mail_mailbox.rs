use jmap::{
    core::Request,
    mail::{MailboxGetRequest, MailboxGetResponse, MailboxQueryRequest},
};

mod auth;

#[tokio::test]
async fn root_mailbox_query() {
    let client = crate::auth::client().await;

    let mut request = Request::new();

    let query_result_reference = request.push(MailboxQueryRequest {});

    request.push(MailboxGetRequest {
        account_id: client
            .primary_account(jmap::core::CapabilityURI::Mail)
            .unwrap()
            .clone(),
        ids: Some(query_result_reference.ids().into()),
        properties: None,
    });

    let mut response = client.send(request).await.unwrap();

    let mailbox_get = response.pop::<MailboxGetResponse>().unwrap();
}
