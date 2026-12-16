# Security

saseon draws an app's interface; it opens no network connection and reads no file an app does not give it. A flaw in
it may still matter to an app, for one in the calls it makes to the system (`os/`).

## Reporting

Please report a vulnerability privately through GitHub's
[private vulnerability reporting](https://github.com/bunny-holes/saseon/security/advisories/new), not in a public issue.
Say which version and system it affects and how to reproduce it. You will hear back within a week.

## Versions supported

The latest release on crates.io and npm. saseon is 0.x: a fix comes in a new release, not a backport.
