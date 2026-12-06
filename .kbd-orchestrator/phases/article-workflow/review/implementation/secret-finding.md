# Exact secret-scan finding review

Initial staged scan reported one generic-api-key match at boundary-results.json line12. Root and independent article_security_review separately computed the SHA-256 of apps/admin/src/api.mts and confirmed exact equality with sourceDigests. The value is a file hash, not a credential.

Independent verdict: verified false positive; exact temporary finding baseline justified. No credential printed, file changed or test run by reviewer. A one-finding redacted baseline under /tmp is used for the confirmation scan only. No repository/global allowlist or broad rule suppression.
