# Información útil en los stack traces del release.
-keepattributes SourceFile,LineNumberTable

# Puente JNI: los símbolos Java_com_atomictimer_data_RustCore_* se resuelven
# por nombre de clase y de método; R8 no debe renombrar nada de esta clase.
-keep class com.atomictimer.data.RustCore { *; }
