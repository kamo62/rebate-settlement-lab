# Settlement inputs and SAP integration

The starter calculation reads `fixtures/original.tsv` or `fixtures/late-return.tsv`. `fixtures/sap-sample.json` illustrates the envelope and identifiers for a later file-based adapter. Keep one original file per response and preserve the supplied collection order or continuation reference in the import record.

| Source | Interface and identity | Normalised evidence |
| --- | --- | --- |
| Condition contract | OData v4 GET `/sap/opu/odata4/sap/api_condition_contract/srvd_a2x/sap/api_condition_contract/0001/ConditionContract`. Keep the `ConditionContract` identifier. | Capture the eligible product/customer/date rules and the effective condition record, threshold and rate. Pin the contract revision used to settle. |
| Billing items | OData v2 collection `A_BillingDocumentItem` under `/sap/opu/odata/sap/API_BILLING_DOCUMENT_SRV/`. Keep the pair `BillingDocument`, `BillingDocumentItem`. | Map eligible net value and transaction currency. Read header information for the billing date and document classification where needed. |
| Return allocation | Local evidence export keyed by return document and line. | Record the original sales document and line, return value and effective date explicitly. |
| Prior settlement | Local evidence export keyed by contract and settlement period. | Save the approved amount, revision and prior adjustment IDs. |

[Condition Contract read](https://help.sap.com/docs/SAP_S4HANA_CLOUD/185067f43f564a46b421b76a680182f8/14e44c1ca2e74be1a0406c7e4d78273a.html) · [Billing Document operations](https://help.sap.com/docs/SAP_S4HANA_CLOUD/03c04db2a7434731b7fe21dca77440da/a9120b013c9a44efaf417e1a66704901.html)

For the offline adapter, read v4 lists under `value` and v2 lists under `d.results`. Resolve a continuation to another file from the same export. Reject a missing page, a loop or incompatible rows for a repeated key. Parse the ZAR values from decimal strings to cents, rejecting ambiguous precision or unexpected currency. Set aside returns that lack an approved original-document link. Classify credit and debit documents before normalising signs.

Check a billed amount of R102,000 against the 2% all-spend rule. Load a later R4,000 return twice under the same identifier. The reference result is one return, a new R98,000 eligible basis, and a single R2,040 reversal against the previous settlement. Add a revised return and a marginal-tier contract as separate cases. The reviewer should be able to trace the adjustment from the contract revision to the billing and return records.
