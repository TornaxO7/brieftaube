---
name: jmap-spec
description: JMAP specification (RFC 8620 Core, RFC 8621 Mail). Use for any question about JMAP methods, objects, errors, push, sync and state.
---

# JMAP specification

This folder holds both RFCs as original plain text:

- `rfc8620-core.txt` — RFC 8620, JMAP Core (session, request/response, standard methods, errors, binary data, push)
- `rfc8621-mail.txt` — RFC 8621, JMAP for Mail (Mailbox, Thread, Email, Identity, EmailSubmission, VacationResponse)

## How to answer

**Never answer from memory.** Look up every JMAP claim in the RFC and cite it with file and section.

1. Find the section in the index below.
2. Jump to its heading. Headings in the body start at column 0, while table-of-contents entries are indented, so anchoring with `^` finds only the real heading:
   ```sh
   grep -n '^4\.4\.  ' rfc8621-mail.txt      # Email/query
   ```
   Then read from that line number up to the next heading of the same or a higher level.
3. If it isn't in the index (property names, error codes, arguments), search the full text:
   ```sh
   grep -n 'anchorOffset' rfc8620-core.txt rfc8621-mail.txt
   grep -n '"cannotCalculateChanges"' rfc8620-core.txt
   ```
4. **Quote the section**, with a verbatim excerpt and its location, e.g. "rfc8620 §5.2 (/changes): …".
5. RFC 8621 builds on RFC 8620. `Email/query`, for example, inherits its arguments from `/query` (rfc8620 §5.5) and only adds filtering and sorting. For method questions, read both places.

## Index

### rfc8620-core.txt (RFC 8620, Core)

| Topic | Section |
|---|---|
| Data types Id, Int/UnsignedInt, Date/UTCDate | §1.2 – §1.4 |
| Accounts, data types and records | §1.6.2, §1.6.3 |
| The JMAP API model | §1.7 |
| Session resource (capabilities, accounts, apiUrl, state) | §2 |
| Autodiscovery (.well-known/jmap, SRV) | §2.2 |
| Request object (using, methodCalls, createdIds) | §3.3 |
| Response object (methodResponses, sessionState) | §3.4 |
| Invocation data type | §3.2 |
| Request-level errors (urn:ietf:params:jmap:error:…) | §3.6.1 |
| Method-level errors (`error` response, e.g. serverFail, invalidArguments, accountNotFound) | §3.6.2 |
| References to previous method results (`#`, ResultReference) | §3.7 |
| Core/echo | §4 |
| Standard method /get | §5.1 |
| /changes (state-based sync, cannotCalculateChanges) | §5.2 |
| /set (create/update/destroy, ifInState, SetError) | §5.3 |
| /copy | §5.4 |
| /query (filter, sort, position, anchor, limit, queryState) | §5.5 |
| /queryChanges (added/removed, upToId) | §5.6 |
| Examples of the standard methods | §5.7 |
| Uploading binary data | §6.1 |
| Downloading binary data | §6.2 |
| Blob/copy | §6.3 |
| Push: StateChange object | §7.1 |
| PushSubscription (/get, /set) | §7.2 |
| EventSource (server-sent events) | §7.3 |
| Security considerations | §8 |
| Error codes registry | §9.5 |

### rfc8621-mail.txt (RFC 8621, Mail)

| Topic | Section |
|---|---|
| Capabilities `urn:ietf:params:jmap:mail` | §1.3.1 |
| Capabilities `…:submission` | §1.3.2 |
| Capabilities `…:vacationresponse` | §1.3.3 |
| Push types for mail (EmailDelivery) | §1.5 |
| Mailbox object (role, sortOrder, myRights, …) | §2 |
| Mailbox/get, /changes, /query, /queryChanges, /set | §2.1 – §2.5 |
| Thread object, Thread/get, Thread/changes | §3, §3.1, §3.2 |
| Email object: metadata (keywords, mailboxIds, receivedAt, …) | §4.1.1 |
| Header field parsed forms (asRaw, asText, asAddresses, …) | §4.1.2 |
| Header field properties (from, to, subject, …) | §4.1.3 |
| Body parts (EmailBodyPart, textBody, htmlBody, bodyValues) | §4.1.4 |
| Email/get (bodyProperties, fetchTextBodyValues, …) | §4.2 |
| Email/changes | §4.3 |
| Email/query | §4.4 |
| Email/query: filtering (FilterCondition) | §4.4.1 |
| Email/query: sorting | §4.4.2 |
| Email/query: thread collapsing | §4.4.3 |
| Email/queryChanges | §4.5 |
| Email/set | §4.6 |
| Email/copy | §4.7 |
| Email/import | §4.8 |
| Email/parse | §4.9 |
| SearchSnippet/get | §5.1 |
| Identity object, /get, /changes, /set | §6, §6.1 – §6.3 |
| EmailSubmission object (envelope, undoStatus, …) | §7 |
| EmailSubmission/get, /changes, /query, /queryChanges | §7.1 – §7.4 |
| EmailSubmission/set (onSuccessUpdateEmail, …) | §7.5 |
| VacationResponse/get, /set | §8.1, §8.2 |
| Security: displaying HTML email | §9.2 |
| Keywords `$draft`, `$seen`, `$flagged`, `$answered` | §10.4 |
| Mailbox roles (inbox, …) | §10.5 |
| Mail error codes (mailboxHasChild, mailboxHasEmail, blobNotFound, tooManyKeywords, tooManyMailboxes, invalidEmail, tooManyRecipients, noRecipients, invalidRecipients) | §10.6 |
