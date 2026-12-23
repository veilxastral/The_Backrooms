package com.liminal.backrooms

import android.content.Context
import android.util.Base64
import androidx.credentials.ClearCredentialStateRequest
import androidx.credentials.CredentialManager
import androidx.credentials.CustomCredential
import androidx.credentials.GetCredentialRequest
import androidx.credentials.exceptions.GetCredentialCancellationException
import androidx.credentials.exceptions.GetCredentialException
import com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential
import org.json.JSONObject

sealed class GoogleAuthResult {
    data class Success(
        val sub: String,
        val email: String,
        val displayName: String,
        val photoUrl: String
    ) : GoogleAuthResult()

    data class NotConfigured(val message: String) : GoogleAuthResult()
    data class Cancelled(val message: String) : GoogleAuthResult()
    data class Error(val message: String) : GoogleAuthResult()
}

object GoogleAuthManager {
    fun isConfigured(): Boolean = BuildConfig.GOOGLE_WEB_CLIENT_ID.isNotBlank()

    suspend fun signIn(activityContext: Context, lang: AppLang): GoogleAuthResult {
        val webClientId = BuildConfig.GOOGLE_WEB_CLIENT_ID.trim()
        if (webClientId.isEmpty()) {
            val msg = if (lang == AppLang.EN) {
                "Google OAuth Web Client ID is not configured yet (-PgoogleWebClientId). Local profile remains active."
            } else {
                "Google OAuth Web Client ID henüz eklenmedi (-PgoogleWebClientId). Yerel/Misafir profil aktif."
            }
            return GoogleAuthResult.NotConfigured(msg)
        }

        return try {
            val manager = CredentialManager.create(activityContext)
            val option = GetSignInWithGoogleOption.Builder(webClientId).build()
            val request = GetCredentialRequest.Builder()
                .addCredentialOption(option)
                .build()

            val response = manager.getCredential(context = activityContext, request = request)
            val cred = response.credential
            if (cred is CustomCredential && cred.type == GoogleIdTokenCredential.TYPE_GOOGLE_ID_TOKEN_CREDENTIAL) {
                val googleCred = GoogleIdTokenCredential.createFrom(cred.data)
                val email = extractJwtClaim(googleCred.idToken, "email").ifBlank { googleCred.email.orEmpty() }
                val sub = extractJwtClaim(googleCred.idToken, "sub").ifBlank { googleCred.uniqueId }
                val displayName = googleCred.displayName
                    ?.takeIf { it.isNotBlank() }
                    ?: email.substringBefore("@").take(16)
                GoogleAuthResult.Success(
                    sub = sub,
                    email = email,
                    displayName = displayName,
                    photoUrl = googleCred.profilePictureUri?.toString().orEmpty()
                )
            } else {
                GoogleAuthResult.Error(
                    if (lang == AppLang.EN) "Unsupported credential response."
                    else "Desteklenmeyen kimlik doğrulama yanıtı."
                )
            }
        } catch (_: GetCredentialCancellationException) {
            GoogleAuthResult.Cancelled(
                if (lang == AppLang.EN) "Google Sign-In cancelled."
                else "Google Girişi iptal edildi."
            )
        } catch (ex: GetCredentialException) {
            GoogleAuthResult.Error(ex.errorMessage?.toString() ?: ex.localizedMessage ?: "Credential error")
        } catch (t: Throwable) {
            GoogleAuthResult.Error(t.localizedMessage ?: "Sign-in failed")
        }
    }

    suspend fun signOut(context: Context) {
        try {
            val manager = CredentialManager.create(context)
            manager.clearCredentialState(ClearCredentialStateRequest())
        } catch (_: Throwable) {
            // Best-effort clear of cached credential state
        }
    }

    private fun extractJwtClaim(jwt: String, key: String): String {
        return try {
            val parts = jwt.split(".")
            if (parts.size < 2) return ""
            val payloadBytes = Base64.decode(parts[1], Base64.URL_SAFE or Base64.NO_PADDING or Base64.NO_WRAP)
            val obj = JSONObject(String(payloadBytes, Charsets.UTF_8))
            obj.optString(key, "")
        } catch (_: Throwable) {
            ""
        }
    }
}
