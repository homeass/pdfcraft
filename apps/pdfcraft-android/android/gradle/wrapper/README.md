# Gradle wrapper JAR

`gradle-wrapper.jar` is a binary file (43,764 bytes, SHA-256
`7d3a4ac4de1c32b59bc6a4eb8ecb8e612ccd0cf1ae1e99f66902da64df296172`).
This fork's `feat/android` branch was pushed through a text-only gateway, so the
exact binary is kept here as base64 (`gradle-wrapper.jar.base64`) instead of
being committed directly.

Restore it before the first `./gradlew` run (the script verifies the SHA-256):

```sh
./gradle/wrapper/restore-wrapper.sh
```

Or manually:

```sh
base64 -d gradle-wrapper.jar.base64 > gradle-wrapper.jar
```

Alternatively, with Gradle 8.13 installed: `gradle wrapper --gradle-version 8.13`.
