package com.haricalcx.haribrowser.security

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.BeforeClass
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Exercises the actual Rust JNI entry point in an Android process.
 *
 * Unlike local JVM tests, these tests fail if the native library is missing,
 * the exported JNI symbol does not match the Kotlin declaration, or Java
 * string conversion fails at the native boundary.
 */
@RunWith(AndroidJUnit4::class)
class RustUrlNativeBridgeInstrumentedTest {
    private val bridge = RustUrlNativeBridge()

    @Test
    fun classifiesHttpAndHttpsThroughJni() {
        assertEquals(1, bridge.classifyUrl("https://example.com/path"))
        assertEquals(2, bridge.classifyUrl("http://example.com"))
    }

    @Test
    fun classifiesOtherAbsoluteSchemesThroughJni() {
        assertEquals(3, bridge.classifyUrl("mailto:hello@example.com"))
    }

    @Test
    fun preservesUnicodeInputAcrossJniBoundary() {
        assertEquals(1, bridge.classifyUrl("https://пример.рф/path"))
    }

    @Test
    fun rejectsMalformedAndOversizedInputThroughJni() {
        assertEquals(0, bridge.classifyUrl("https://"))
        assertEquals(0, bridge.classifyUrl("https://example.com/%ZZ"))
        assertEquals(0, bridge.classifyUrl("https://example.com/" + "a".repeat(8_200)))
    }

    companion object {
        @JvmStatic
        @BeforeClass
        fun loadNativeLibrary() {
            // Deliberately fail the test rather than silently exercising Kotlin fallback.
            System.loadLibrary("hari_url_guard")
        }
    }
}
