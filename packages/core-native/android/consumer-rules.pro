# La bibliothèque Rust appelle ces classes par leur nom (JNI) : R8 ne le voit pas.
-keep class com.tentacletv.core.** { *; }
-keep, includedescriptorclasses class org.rustls.platformverifier.** { *; }
