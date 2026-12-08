# Security Policy

## Supported versions

Security fixes are directed at the current repository branch. No release
support policy is currently published.

## Reporting a vulnerability

Please do not publish exploit details, private keys, account secrets, or
unpatched vulnerability details in a public issue.

Use GitHub's private vulnerability reporting / Security Advisories feature for
this repository when available. If private reporting is unavailable, contact
the repository maintainers through GitHub and request a private reporting
channel before sharing sensitive technical details.

Include the affected contract and revision, impact, prerequisites, and a
minimal reproduction that does not expose real funds or credentials. Allow
maintainers time to investigate and coordinate a fix before public disclosure.

## Current security limitation

The `zk-verifier` contract interface currently rejects every proof. Do not
re-enable proof acceptance until a sound verifier has been integrated,
independently reviewed, and tested against adversarial proofs and public-input
replay.
