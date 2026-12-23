# Preserve JNI bridge entry points and method signatures exactly for libbackrooms.so
-keep class com.liminal.backrooms.NativeBridge {
    public *;
    native <methods>;
}
-keepclasseswithmembernames,includedescriptorclasses class com.liminal.backrooms.NativeBridge {
    native <methods>;
}
-keepattributes *Annotation*,Signature,InnerClasses,EnclosingMethod
