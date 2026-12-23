# Preserve JNI bridge entry points and method signatures exactly for libbackrooms.so
-keep class com.liminal.backrooms.NativeBridge {
    public *;
    native <methods>;
}
-keepclasseswithmembernames,includedescriptorclasses class com.liminal.backrooms.NativeBridge {
    native <methods>;
}
-keepattributes *Annotation*,Signature,InnerClasses,EnclosingMethod

# Preserve Android Credential Manager / Google Sign-In provider classes under R8
-keep class androidx.credentials.** { *; }
-keep class com.google.android.libraries.identity.googleid.** { *; }
-dontwarn androidx.credentials.**
-dontwarn com.google.android.libraries.identity.googleid.**

