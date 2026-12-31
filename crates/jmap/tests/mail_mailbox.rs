use jmap::{
    core::{CapabilityURI, QueryFilter, Request},
    mail::{MailboxFilter, MailboxGetRequest, MailboxGetResponse, MailboxQueryRequest},
};

mod auth;

#[tokio::test]
async fn root_mailbox_query() {
    let client = crate::auth::client().await;
    let account_id = client.primary_account(CapabilityURI::Mail).unwrap().clone();

    let mut request = Request::new();

    let query_result_reference = request.push(MailboxQueryRequest {
        account_id: account_id.clone(),
        filter: Some(MailboxFilter::ParentId(None).into()),
    });

    request.push(MailboxGetRequest {
        account_id: account_id.clone(),
        ids: Some(query_result_reference.ids().into()),
        properties: None,
    });

    let mut response = client.send(request).await.unwrap();

    let mailbox_get = response.pop::<MailboxGetResponse>().unwrap();
}
