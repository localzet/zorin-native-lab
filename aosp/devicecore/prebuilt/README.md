# APK prebuilt slot

`Android.bp` expects `Zorin-Native-Lab-v2.0.apk` here when building the optional `ZorinNativeLab` import inside AOSP.

The public Git source does not commit APK artifacts. Run `../../../scripts/sync-aosp-prebuilt.sh` after building the APK locally, or copy a trusted release APK here before the Soong build.
