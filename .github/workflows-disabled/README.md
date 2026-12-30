# Archived workflows

This fork runs the APK build in [android.yml](../workflows/android.yml).
Other automations are kept here, outside GitHub Actions' workflow discovery directory.

To restore an automation, move its YAML file into `.github/workflows/` and restore
any reusable workflows it calls there as well.

The APK workflow reads `STARLING_DEBUG_KEYSTORE_BASE64` from repository secrets.
Keep that signing key when changing the build: later APKs need the same package
identity and certificate to update an installed build. The workflow summary links
to the downloadable APK. Android's update code is supplied through
`SUNRISE_ANDROID_VERSION_CODE`; local builds use the release code by default.
