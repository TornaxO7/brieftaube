use jmap::{
    core::{CapabilityURI, Comparator, QueryFilter, Request},
    mail::{
        MailboxComparatorProperty, MailboxFilter, MailboxGetRequest, MailboxGetResponse,
        MailboxProperty, MailboxQueryRequest,
    },
};

mod auth;

#[tokio::test]
async fn root_mailbox_query() {
    let client = crate::auth::client().await;

    let account_id = client.primary_account(CapabilityURI::Mail).unwrap().clone();

    let mut request = Request::new();

    let query_result_reference = request.push(
        MailboxQueryRequest::builder()
            .account_id(account_id.clone())
            .filter(QueryFilter::and([MailboxFilter::builder()
                .parent_id(None)
                .build()
                .into()]))
            .sort([Comparator::builder()
                .property(MailboxComparatorProperty::SortOrder)
                .build()])
            .build(),
    );

    request.push(
        MailboxGetRequest::builder()
            .account_id(account_id.clone())
            .ids(query_result_reference.ids())
            .properties([MailboxProperty::Id, MailboxProperty::Name])
            .build(),
    );

    let mut response = client.send(request).await.unwrap();

    let mailbox_get = response.pop::<MailboxGetResponse>().unwrap();
}
