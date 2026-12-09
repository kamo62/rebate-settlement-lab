# Supplier Rebate Settlement Lab

An offline Rust starter for explaining how a late return changes a rebate. For this contract, a supplier pays 2% of all eligible spend once the R100,000 threshold is reached. The original R102,000 qualifies for R2,040. A late R4,000 return drops it to R98,000 and the checker proposes a R2,040 reversal.

```sh
cargo test --offline --locked
cargo run --offline --locked -- fixtures/original.tsv
cargo run --offline --locked -- fixtures/late-return.tsv
```

The TSV contains a contract threshold in cents and a rate in basis points, the amount of the previous settlement, sale records and returns linked to the original sale. Repeated copies of the same return reference count once. A reused return reference with different data is rejected. Use ZAR and round the final nonnegative rebate to the nearest cent, rounding halves up.

For a future adapter, read the condition contract and its rates and business-volume criteria through the SAP OData v4 `ConditionContract` entity. Read invoice items through the Billing Document v2 `A_BillingDocumentItem` entity. Supply the original-sale link and previous settlement independently. The abbreviated synthetic JSON shows an illustrative subset. [Condition Contract read](https://help.sap.com/docs/SAP_S4HANA_CLOUD/185067f43f564a46b421b76a680182f8/14e44c1ca2e74be1a0406c7e4d78273a.html) · [Billing Document read](https://help.sap.com/docs/SAP_S4HANA_CLOUD/03c04db2a7434731b7fe21dca77440da/fe6f3eda2f914d81b512493fd79e9769.html)

[Offline import contract](docs/IMPORT.md) · [Roadmap](ROADMAP.md) · [MIT licence](LICENSE)
