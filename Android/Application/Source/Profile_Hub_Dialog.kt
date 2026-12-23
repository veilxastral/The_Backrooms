package com.liminal.backrooms.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AccountCircle
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.DeleteForever
import androidx.compose.material.icons.rounded.EmojiEvents
import androidx.compose.material.icons.rounded.Flag
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.automirrored.rounded.Logout
import androidx.compose.material.icons.rounded.Person
import androidx.compose.material.icons.rounded.Shield
import androidx.compose.material.icons.rounded.ShoppingBag
import androidx.compose.material.icons.rounded.Star
import androidx.compose.material.icons.rounded.Style
import androidx.compose.material.icons.rounded.Verified
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.liminal.backrooms.AccountType
import com.liminal.backrooms.AppLang
import com.liminal.backrooms.BannerCatalog
import com.liminal.backrooms.BattlePassCatalog
import com.liminal.backrooms.BattlePassTier
import com.liminal.backrooms.FootprintCatalog
import com.liminal.backrooms.FootprintCosmetic
import com.liminal.backrooms.GoogleAuthManager
import com.liminal.backrooms.GoogleAuthResult
import com.liminal.backrooms.ItemRarity
import com.liminal.backrooms.LocalAppStrings
import com.liminal.backrooms.PassReward
import com.liminal.backrooms.PlayerProfileState
import com.liminal.backrooms.ProgressionCalculator
import com.liminal.backrooms.RewardKind
import com.liminal.backrooms.SuitCatalog
import com.liminal.backrooms.SuitCosmetic
import kotlinx.coroutines.launch

enum class ProfileHubTab { PROFILE, SHOP, WARDROBE, BATTLE_PASS }

private enum class ShopFilter { ALL, SUITS, FOOTPRINTS, BANNERS }

@Composable
fun ProfileHubDialog(
    initialTab: ProfileHubTab,
    profile: PlayerProfileState,
    playerCallsign: String,
    lang: AppLang,
    onUpdateProfile: (PlayerProfileState) -> Unit,
    onApplyCallsign: (String) -> Unit,
    onResetLocalProfile: () -> Unit,
    onDismiss: () -> Unit
) {
    val s = LocalAppStrings.current
    var activeTab by remember { mutableStateOf(initialTab) }
    var feedbackMsg by remember { mutableStateOf<String?>(null) }
    var feedbackAccent by remember { mutableStateOf(LiminalColors.AmberPhosphor) }

    fun toast(msg: String, accent: Color = LiminalColors.SignalGreen) {
        feedbackMsg = msg
        feedbackAccent = accent
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0xB8040604))
            .clickable(onClick = onDismiss)
            .safeDrawingPadding()
            .padding(horizontal = 14.dp, vertical = 6.dp),
        contentAlignment = Alignment.Center
    ) {
        TacticalPanel(
            modifier = Modifier
                .fillMaxWidth(0.96f)
                .fillMaxHeight(0.96f)
                .clickable(enabled = false) {},
            backgroundColor = LiminalColors.ObsidianPanel,
            borderColor = LiminalColors.AmberPhosphor.copy(alpha = 0.65f)
        ) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(horizontal = 12.dp, vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(5.dp)
            ) {
                // Header Strip
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        val lv = profile.levelProgress.level
                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(3.dp))
                                .background(LiminalColors.AmberPhosphor)
                                .padding(horizontal = 8.dp, vertical = 3.dp)
                        ) {
                            Text(
                                text = "LV $lv",
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Black,
                                fontSize = 11.sp,
                                color = LiminalColors.ObsidianDeep,
                                style = TnumStyle
                            )
                        }
                        Text(
                            text = if (lang == AppLang.EN) "OPERATIVE ARCHIVE" else "OPERATÖR ARŞİVİ",
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Black,
                            fontSize = 14.sp,
                            letterSpacing = 1.6.sp,
                            color = LiminalColors.BoneWhite
                        )
                    }
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        // Almond Credits Pill (BP)
                        Row(
                            modifier = Modifier
                                .clip(RoundedCornerShape(3.dp))
                                .background(Color(0x881A2218))
                                .border(1.dp, LiminalColors.AmberPhosphor.copy(alpha = 0.65f), RoundedCornerShape(3.dp))
                                .padding(horizontal = 9.dp, vertical = 4.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(5.dp)
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Star,
                                contentDescription = null,
                                tint = LiminalColors.AmberPhosphor,
                                modifier = Modifier.size(13.dp)
                            )
                            Text(
                                text = "${profile.almondCredits} BP",
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Black,
                                fontSize = 11.sp,
                                color = LiminalColors.AmberPhosphor,
                                style = TnumStyle
                            )
                        }
                        Box(
                            modifier = Modifier
                                .size(38.dp)
                                .clip(RoundedCornerShape(3.dp))
                                .background(Color(0x661C2017))
                                .border(0.8.dp, LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                                .clickable(onClick = onDismiss),
                            contentAlignment = Alignment.Center
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Close,
                                contentDescription = s.close,
                                tint = LiminalColors.BoneMuted,
                                modifier = Modifier.size(19.dp)
                            )
                        }
                    }
                }

                // 4 Main Studio Tabs
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    HubTabChip(
                        label = s.tabProfile,
                        icon = Icons.Rounded.Person,
                        selected = activeTab == ProfileHubTab.PROFILE,
                        accent = LiminalColors.PhosphorCyan,
                        modifier = Modifier.weight(1f),
                        onClick = { activeTab = ProfileHubTab.PROFILE; feedbackMsg = null }
                    )
                    HubTabChip(
                        label = s.tabShop,
                        icon = Icons.Rounded.ShoppingBag,
                        selected = activeTab == ProfileHubTab.SHOP,
                        accent = LiminalColors.AmberPhosphor,
                        modifier = Modifier.weight(1f),
                        onClick = { activeTab = ProfileHubTab.SHOP; feedbackMsg = null }
                    )
                    HubTabChip(
                        label = s.tabWardrobe,
                        icon = Icons.Rounded.Style,
                        selected = activeTab == ProfileHubTab.WARDROBE,
                        accent = LiminalColors.SignalGreen,
                        modifier = Modifier.weight(1f),
                        onClick = { activeTab = ProfileHubTab.WARDROBE; feedbackMsg = null }
                    )
                    HubTabChip(
                        label = s.tabBattlePass,
                        icon = Icons.Rounded.EmojiEvents,
                        selected = activeTab == ProfileHubTab.BATTLE_PASS,
                        accent = LiminalColors.HazardOrange,
                        modifier = Modifier.weight(1f),
                        onClick = { activeTab = ProfileHubTab.BATTLE_PASS; feedbackMsg = null }
                    )
                }

                HazardStripeBar(height = 2.dp)

                // Feedback toast strip
                feedbackMsg?.let { msg ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(3.dp))
                            .background(feedbackAccent.copy(alpha = 0.14f))
                            .border(0.8.dp, feedbackAccent.copy(alpha = 0.65f), RoundedCornerShape(3.dp))
                            .padding(horizontal = 10.dp, vertical = 5.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        Icon(Icons.Rounded.Verified, contentDescription = null, tint = feedbackAccent, modifier = Modifier.size(13.dp))
                        Text(
                            text = msg,
                            fontFamily = MonoFamily,
                            fontSize = 10.sp,
                            color = feedbackAccent,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                }

                // Body
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                ) {
                    when (activeTab) {
                        ProfileHubTab.PROFILE -> ProfileTabContent(
                            profile = profile,
                            playerCallsign = playerCallsign,
                            lang = lang,
                            onUpdateProfile = onUpdateProfile,
                            onApplyCallsign = onApplyCallsign,
                            onResetLocalProfile = onResetLocalProfile,
                            onToast = ::toast
                        )

                        ProfileHubTab.SHOP -> ShopTabContent(
                            profile = profile,
                            lang = lang,
                            onUpdateProfile = onUpdateProfile,
                            onToast = ::toast
                        )

                        ProfileHubTab.WARDROBE -> WardrobeTabContent(
                            profile = profile,
                            lang = lang,
                            onUpdateProfile = onUpdateProfile,
                            onToast = ::toast
                        )

                        ProfileHubTab.BATTLE_PASS -> BattlePassTabContent(
                            profile = profile,
                            lang = lang,
                            onUpdateProfile = onUpdateProfile,
                            onToast = ::toast
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun HubTabChip(
    label: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    selected: Boolean,
    accent: Color,
    modifier: Modifier = Modifier,
    onClick: () -> Unit
) {
    val shape = RoundedCornerShape(3.dp)
    Row(
        modifier = modifier
            .height(36.dp)
            .clip(shape)
            .background(if (selected) accent.copy(alpha = 0.22f) else Color(0x66121610))
            .border(1.dp, if (selected) accent else LiminalColors.HairlineSubtle, shape)
            .clickable(onClick = onClick)
            .padding(horizontal = 8.dp),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = if (selected) accent else LiminalColors.BoneMuted,
            modifier = Modifier.size(14.dp)
        )
        Spacer(Modifier.width(5.dp))
        Text(
            text = label,
            fontFamily = MonoFamily,
            fontWeight = if (selected) FontWeight.Black else FontWeight.SemiBold,
            fontSize = 10.5.sp,
            letterSpacing = 0.6.sp,
            color = if (selected) accent else LiminalColors.BoneMuted,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )
    }
}

@Composable
private fun ProfileTabContent(
    profile: PlayerProfileState,
    playerCallsign: String,
    lang: AppLang,
    onUpdateProfile: (PlayerProfileState) -> Unit,
    onApplyCallsign: (String) -> Unit,
    onResetLocalProfile: () -> Unit,
    onToast: (String, Color) -> Unit
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val s = LocalAppStrings.current
    var busyAuth by remember { mutableStateOf(false) }
    var confirmReset by remember { mutableStateOf(false) }

    val banner = profile.equippedBanner
    val suit = profile.equippedSuit
    val lp = profile.levelProgress
    val rankTitle = ProgressionCalculator.rankTitle(lp.level, lang)

    Row(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        // Left Column: Banner Card + Google Account Auth
        Column(
            modifier = Modifier.weight(1.1f),
            verticalArrangement = Arrangement.spacedBy(7.dp)
        ) {
            // Equipped Banner Header
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(4.dp))
                    .background(Brush.horizontalGradient(listOf(banner.bgStart, banner.bgEnd)))
                    .border(1.dp, banner.accent.copy(alpha = 0.72f), RoundedCornerShape(4.dp))
                    .padding(horizontal = 10.dp, vertical = 8.dp)
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    SuitEmblemCanvas(suit = suit, sizeDp = 42)
                    Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            Text(
                                text = if (profile.accountType == AccountType.GOOGLE && profile.googleDisplayName.isNotBlank())
                                    profile.googleDisplayName else playerCallsign,
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Black,
                                fontSize = 14.sp,
                                color = LiminalColors.BoneWhite,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            StatusPill(banner.tag, banner.accent)
                        }
                        Text(
                            text = rankTitle,
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Bold,
                            fontSize = 9.sp,
                            letterSpacing = 1.sp,
                            color = banner.accent
                        )
                        // XP Bar
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(6.dp)
                                .clip(RoundedCornerShape(2.dp))
                                .background(Color(0xAA080A07))
                                .border(0.6.dp, banner.accent.copy(alpha = 0.45f), RoundedCornerShape(2.dp))
                        ) {
                            Box(
                                modifier = Modifier
                                    .fillMaxHeight()
                                    .fillMaxWidth(lp.fraction.coerceIn(0.02f, 1f))
                                    .background(banner.accent)
                            )
                        }
                        Text(
                            text = "LV ${lp.level} · ${lp.xpIntoLevel} / ${lp.xpForNextLevel} XP",
                            fontFamily = MonoFamily,
                            fontSize = 9.sp,
                            color = LiminalColors.BoneMuted,
                            style = TnumStyle
                        )
                    }
                }
            }

            // Real Google Sign-In / Credential Manager Card
            TacticalPanel(
                backgroundColor = Color(0xCC0D110C),
                borderColor = if (profile.accountType == AccountType.GOOGLE)
                    LiminalColors.SignalGreen.copy(alpha = 0.6f)
                else LiminalColors.PhosphorCyan.copy(alpha = 0.45f),
                showCorners = false
            ) {
                Column(
                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 8.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.AccountCircle,
                                contentDescription = null,
                                tint = if (profile.accountType == AccountType.GOOGLE)
                                    LiminalColors.SignalGreen else LiminalColors.PhosphorCyan,
                                modifier = Modifier.size(18.dp)
                            )
                            Text(
                                text = s.googleAccountHeader,
                                fontFamily = MonoFamily,
                                fontWeight = FontWeight.Bold,
                                fontSize = 11.sp,
                                color = LiminalColors.BoneWhite
                            )
                        }
                        StatusPill(
                            text = if (profile.accountType == AccountType.GOOGLE) s.accountGoogle else s.accountGuest,
                            color = if (profile.accountType == AccountType.GOOGLE)
                                LiminalColors.SignalGreen else LiminalColors.AmberPhosphor
                        )
                    }

                    if (profile.accountType == AccountType.GOOGLE) {
                        Text(
                            text = profile.googleEmail,
                            fontFamily = MonoFamily,
                            fontSize = 10.sp,
                            color = LiminalColors.BoneMuted
                        )
                        TacticalButton(
                            text = s.googleSignOut,
                            icon = Icons.AutoMirrored.Rounded.Logout,
                            accent = LiminalColors.HazardOrange,
                            height = 34.dp,
                            onClick = {
                                scope.launch {
                                    GoogleAuthManager.signOut(context)
                                    onUpdateProfile(
                                        profile.copy(
                                            accountType = AccountType.GUEST,
                                            googleSub = "",
                                            googleEmail = "",
                                            googleDisplayName = "",
                                            googlePhotoUrl = ""
                                        )
                                    )
                                    onToast(
                                        if (lang == AppLang.EN) "Signed out. Switched back to local profile."
                                        else "Çıkış yapıldı. Yerel profil aktif.",
                                        LiminalColors.AmberPhosphor
                                    )
                                }
                            }
                        )
                    } else {
                        val oauthReady = GoogleAuthManager.isConfigured()
                        Text(
                            text = if (oauthReady) {
                                if (lang == AppLang.EN) "Link your Google account via Android Credential Manager."
                                else "Android Credential Manager ile Google hesabını bağla."
                            } else {
                                if (lang == AppLang.EN) "OAuth Web Client ID pending (Google Cloud). Guest profile saves locally on device."
                                else "Google OAuth Web Client ID bekleniyor. Misafir profil cihazda yerel olarak kaydedilir."
                            },
                            fontFamily = MonoFamily,
                            fontSize = 9.5.sp,
                            color = LiminalColors.BoneMuted
                        )
                        TacticalButton(
                            text = if (busyAuth) "..." else s.googleSignIn,
                            icon = Icons.Rounded.Shield,
                            accent = if (oauthReady) LiminalColors.SignalGreen else LiminalColors.PhosphorCyan,
                            filled = oauthReady,
                            height = 36.dp,
                            modifier = Modifier.fillMaxWidth(),
                            onClick = {
                                if (busyAuth) return@TacticalButton
                                busyAuth = true
                                scope.launch {
                                    when (val res = GoogleAuthManager.signIn(context, lang)) {
                                        is GoogleAuthResult.Success -> {
                                            onUpdateProfile(
                                                profile.copy(
                                                    accountType = AccountType.GOOGLE,
                                                    googleSub = res.sub,
                                                    googleEmail = res.email,
                                                    googleDisplayName = res.displayName,
                                                    googlePhotoUrl = res.photoUrl
                                                )
                                            )
                                            onApplyCallsign(res.displayName.take(16))
                                            onToast(
                                                if (lang == AppLang.EN) "Signed in as ${res.email}"
                                                else "Google girişi başarılı: ${res.email}",
                                                LiminalColors.SignalGreen
                                            )
                                        }

                                        is GoogleAuthResult.NotConfigured ->
                                            onToast(res.message, LiminalColors.AmberPhosphor)

                                        is GoogleAuthResult.Cancelled ->
                                            onToast(res.message, LiminalColors.BoneMuted)

                                        is GoogleAuthResult.Error ->
                                            onToast(res.message, LiminalColors.EmergencyCrimson)
                                    }
                                    busyAuth = false
                                }
                            }
                        )
                    }
                }
            }
        }

        // Right Column: Career Telemetry + Danger Zone Delete Local Data
        Column(
            modifier = Modifier.weight(0.9f),
            verticalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            Text(
                text = s.careerStatsHeader,
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Bold,
                fontSize = 10.sp,
                letterSpacing = 1.2.sp,
                color = LiminalColors.AmberPhosphor
            )
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                CareerTile(s.statEscapes, profile.escapes.toString(), LiminalColors.SignalGreen, Modifier.weight(1f))
                CareerTile(
                    if (lang == AppLang.EN) "RUNS" else "SEFER",
                    profile.runsCompleted.toString(),
                    LiminalColors.BoneWhite,
                    Modifier.weight(1f)
                )
            }
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                CareerTile(s.statDistance, "%.0fm".format(profile.totalDistanceM), LiminalColors.AmberPhosphor, Modifier.weight(1f))
                CareerTile(s.statFuses, profile.totalFuses.toString(), LiminalColors.HazardOrange, Modifier.weight(1f))
            }
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                CareerTile(s.statNotes, profile.totalNotes.toString(), LiminalColors.PhosphorCyan, Modifier.weight(1f))
                CareerTile(s.statRevives, profile.totalRevives.toString(), LiminalColors.SignalGreen, Modifier.weight(1f))
            }
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                CareerTile(
                    if (lang == AppLang.EN) "SUITS" else "KOSTÜM",
                    "${profile.unlockedSuitIds.size}/${SuitCatalog.items.size}",
                    LiminalColors.AmberPhosphor,
                    Modifier.weight(1f)
                )
                CareerTile(
                    if (lang == AppLang.EN) "TRAILS" else "AYAK İZİ",
                    "${profile.unlockedFootprintIds.size}/${FootprintCatalog.items.size}",
                    LiminalColors.PhosphorCyan,
                    Modifier.weight(1f)
                )
            }

            Spacer(Modifier.height(4.dp))
            if (!confirmReset) {
                TacticalButton(
                    text = s.resetLocalData,
                    icon = Icons.Rounded.DeleteForever,
                    accent = LiminalColors.EmergencyCrimson,
                    height = 34.dp,
                    modifier = Modifier.fillMaxWidth(),
                    onClick = { confirmReset = true }
                )
            } else {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    TacticalButton(
                        text = s.cancel,
                        accent = LiminalColors.BoneMuted,
                        height = 34.dp,
                        modifier = Modifier.weight(1f),
                        onClick = { confirmReset = false }
                    )
                    TacticalButton(
                        text = s.confirm,
                        icon = Icons.Rounded.DeleteForever,
                        accent = LiminalColors.EmergencyCrimson,
                        filled = true,
                        height = 34.dp,
                        modifier = Modifier.weight(1f),
                        onClick = {
                            confirmReset = false
                            onResetLocalProfile()
                            onToast(
                                if (lang == AppLang.EN) "Local profile wiped." else "Yerel profil sıfırlandı.",
                                LiminalColors.EmergencyCrimson
                            )
                        }
                    )
                }
            }
        }
    }
}

@Composable
private fun CareerTile(label: String, value: String, color: Color, modifier: Modifier = Modifier) {
    Column(
        modifier = modifier
            .clip(RoundedCornerShape(3.dp))
            .background(Color(0x99121610))
            .border(0.8.dp, color.copy(alpha = 0.35f), RoundedCornerShape(3.dp))
            .padding(vertical = 5.dp, horizontal = 6.dp),
        horizontalAlignment = Alignment.CenterHorizontally
    ) {
        Text(label, fontFamily = MonoFamily, fontSize = 8.sp, color = LiminalColors.BoneMuted, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Text(value, fontFamily = MonoFamily, fontWeight = FontWeight.Black, fontSize = 12.5.sp, color = color, style = TnumStyle)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ShopTabContent(
    profile: PlayerProfileState,
    lang: AppLang,
    onUpdateProfile: (PlayerProfileState) -> Unit,
    onToast: (String, Color) -> Unit
) {
    var filter by remember { mutableStateOf(ShopFilter.ALL) }
    val scroll = rememberScrollState()

    Column(
        modifier = Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(8.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            TacticalChip(if (lang == AppLang.EN) "ALL" else "TÜMÜ", filter == ShopFilter.ALL, { filter = ShopFilter.ALL })
            TacticalChip(if (lang == AppLang.EN) "SUITS" else "KOSTÜM", filter == ShopFilter.SUITS, { filter = ShopFilter.SUITS }, accent = LiminalColors.AmberPhosphor)
            TacticalChip(if (lang == AppLang.EN) "FOOTPRINTS" else "AYAK İZİ", filter == ShopFilter.FOOTPRINTS, { filter = ShopFilter.FOOTPRINTS }, accent = LiminalColors.PhosphorCyan)
            TacticalChip(if (lang == AppLang.EN) "BANNERS" else "AFİŞ", filter == ShopFilter.BANNERS, { filter = ShopFilter.BANNERS }, accent = LiminalColors.HazardOrange)
        }

        Column(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
                .verticalScroll(scroll)
        ) {
            FlowRow(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                if (filter == ShopFilter.ALL || filter == ShopFilter.SUITS) {
                    SuitCatalog.items.forEach { item ->
                        val owned = item.id in profile.unlockedSuitIds
                        val equipped = profile.equippedSuitId == item.id
                        ShopItemCard(
                            name = if (lang == AppLang.EN) item.nameEn else item.nameTr,
                            desc = if (lang == AppLang.EN) item.descEn else item.descTr,
                            rarity = item.rarity,
                            owned = owned,
                            equipped = equipped,
                            priceBp = item.priceBp,
                            canAfford = profile.almondCredits >= item.priceBp,
                            lang = lang,
                            preview = { SuitEmblemCanvas(item, 42) },
                            onAction = {
                                if (owned) {
                                    onUpdateProfile(profile.copy(equippedSuitId = item.id))
                                    onToast(
                                        if (lang == AppLang.EN) "Suit equipped: ${item.nameEn}" else "Kostüm kuşanıldı: ${item.nameTr}",
                                        LiminalColors.SignalGreen
                                    )
                                } else if (profile.almondCredits >= item.priceBp) {
                                    onUpdateProfile(
                                        profile.copy(
                                            almondCredits = profile.almondCredits - item.priceBp,
                                            unlockedSuitIds = profile.unlockedSuitIds + item.id,
                                            equippedSuitId = item.id
                                        )
                                    )
                                    onToast(
                                        if (lang == AppLang.EN) "Unlocked & equipped ${item.nameEn}" else "Açıldı ve kuşanıldı: ${item.nameTr}",
                                        item.rarity.color
                                    )
                                } else {
                                    onToast(
                                        if (lang == AppLang.EN) "Not enough Almond Credits (BP)." else "Yetersiz Badem Puanı (BP).",
                                        LiminalColors.EmergencyCrimson
                                    )
                                }
                            }
                        )
                    }
                }
                if (filter == ShopFilter.ALL || filter == ShopFilter.FOOTPRINTS) {
                    FootprintCatalog.items.forEach { item ->
                        val owned = item.id in profile.unlockedFootprintIds
                        val equipped = profile.equippedFootprintId == item.id
                        ShopItemCard(
                            name = if (lang == AppLang.EN) item.nameEn else item.nameTr,
                            desc = if (lang == AppLang.EN) item.descEn else item.descTr,
                            rarity = item.rarity,
                            owned = owned,
                            equipped = equipped,
                            priceBp = item.priceBp,
                            canAfford = profile.almondCredits >= item.priceBp,
                            lang = lang,
                            preview = { FootprintPreviewStrip(item, widthDp = 64, heightDp = 42) },
                            onAction = {
                                if (owned) {
                                    onUpdateProfile(profile.copy(equippedFootprintId = item.id))
                                    onToast(
                                        if (lang == AppLang.EN) "Footprints equipped: ${item.nameEn}" else "Ayak izi kuşanıldı: ${item.nameTr}",
                                        LiminalColors.PhosphorCyan
                                    )
                                } else if (profile.almondCredits >= item.priceBp) {
                                    onUpdateProfile(
                                        profile.copy(
                                            almondCredits = profile.almondCredits - item.priceBp,
                                            unlockedFootprintIds = profile.unlockedFootprintIds + item.id,
                                            equippedFootprintId = item.id
                                        )
                                    )
                                    onToast(
                                        if (lang == AppLang.EN) "Unlocked ${item.nameEn}" else "Açıldı: ${item.nameTr}",
                                        item.rarity.color
                                    )
                                } else {
                                    onToast(
                                        if (lang == AppLang.EN) "Not enough Almond Credits (BP)." else "Yetersiz Badem Puanı (BP).",
                                        LiminalColors.EmergencyCrimson
                                    )
                                }
                            }
                        )
                    }
                }
                if (filter == ShopFilter.ALL || filter == ShopFilter.BANNERS) {
                    BannerCatalog.items.forEach { item ->
                        val owned = item.id in profile.unlockedBannerIds
                        val equipped = profile.equippedBannerId == item.id
                        ShopItemCard(
                            name = if (lang == AppLang.EN) item.nameEn else item.nameTr,
                            desc = item.tag,
                            rarity = item.rarity,
                            owned = owned,
                            equipped = equipped,
                            priceBp = item.priceBp,
                            canAfford = profile.almondCredits >= item.priceBp,
                            lang = lang,
                            preview = {
                                Box(
                                    modifier = Modifier
                                        .width(64.dp)
                                        .height(34.dp)
                                        .clip(RoundedCornerShape(3.dp))
                                        .background(Brush.horizontalGradient(listOf(item.bgStart, item.bgEnd)))
                                        .border(1.dp, item.accent, RoundedCornerShape(3.dp)),
                                    contentAlignment = Alignment.Center
                                ) {
                                    Text(item.tag, fontFamily = MonoFamily, fontWeight = FontWeight.Black, fontSize = 9.sp, color = item.accent)
                                }
                            },
                            onAction = {
                                if (owned) {
                                    onUpdateProfile(profile.copy(equippedBannerId = item.id))
                                    onToast(
                                        if (lang == AppLang.EN) "Banner equipped: ${item.nameEn}" else "Afiş kuşanıldı: ${item.nameTr}",
                                        item.accent
                                    )
                                } else if (profile.almondCredits >= item.priceBp) {
                                    onUpdateProfile(
                                        profile.copy(
                                            almondCredits = profile.almondCredits - item.priceBp,
                                            unlockedBannerIds = profile.unlockedBannerIds + item.id,
                                            equippedBannerId = item.id
                                        )
                                    )
                                    onToast(
                                        if (lang == AppLang.EN) "Unlocked ${item.nameEn}" else "Açıldı: ${item.nameTr}",
                                        item.rarity.color
                                    )
                                } else {
                                    onToast(
                                        if (lang == AppLang.EN) "Not enough Almond Credits (BP)." else "Yetersiz Badem Puanı (BP).",
                                        LiminalColors.EmergencyCrimson
                                    )
                                }
                            }
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun ShopItemCard(
    name: String,
    desc: String,
    rarity: ItemRarity,
    owned: Boolean,
    equipped: Boolean,
    priceBp: Int,
    canAfford: Boolean,
    lang: AppLang,
    preview: @Composable () -> Unit,
    onAction: () -> Unit
) {
    val shape = RoundedCornerShape(4.dp)
    Column(
        modifier = Modifier
            .width(186.dp)
            .clip(shape)
            .background(Color(0xC811150F))
            .border(
                width = if (equipped) 1.5.dp else 1.dp,
                color = if (equipped) LiminalColors.SignalGreen else rarity.color.copy(alpha = 0.55f),
                shape = shape
            )
            .padding(7.dp),
        verticalArrangement = Arrangement.spacedBy(3.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            StatusPill(if (lang == AppLang.EN) rarity.labelEn else rarity.labelTr, rarity.color)
            if (equipped) {
                Icon(Icons.Rounded.CheckCircle, contentDescription = null, tint = LiminalColors.SignalGreen, modifier = Modifier.size(14.dp))
            }
        }
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(34.dp),
            contentAlignment = Alignment.Center
        ) { preview() }
        Text(
            text = name,
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Black,
            fontSize = 9.5.sp,
            color = LiminalColors.BoneWhite,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )
        Text(
            text = desc,
            fontFamily = MonoFamily,
            fontSize = 8.sp,
            color = LiminalColors.BoneMuted,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
            lineHeight = 10.sp
        )
        val btnText = when {
            equipped -> if (lang == AppLang.EN) "EQUIPPED" else "KUŞANILDI"
            owned -> if (lang == AppLang.EN) "EQUIP" else "KUŞAN"
            else -> "$priceBp BP"
        }
        val btnColor = when {
            equipped -> LiminalColors.SignalGreen
            owned -> LiminalColors.PhosphorCyan
            canAfford -> LiminalColors.AmberPhosphor
            else -> LiminalColors.BoneFaint
        }
        TacticalButton(
            text = btnText,
            accent = btnColor,
            filled = owned && !equipped || (!owned && canAfford),
            height = 28.dp,
            fontSize = 10.5.sp,
            modifier = Modifier.fillMaxWidth(),
            onClick = onAction
        )
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun WardrobeTabContent(
    profile: PlayerProfileState,
    lang: AppLang,
    onUpdateProfile: (PlayerProfileState) -> Unit,
    onToast: (String, Color) -> Unit
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(7.dp)
    ) {
        // Active Loadout Hero Preview Strip
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(4.dp))
                .background(Brush.horizontalGradient(listOf(profile.equippedBanner.bgStart, Color(0xCC0D110C))))
                .border(1.dp, profile.equippedSuit.primary.copy(alpha = 0.65f), RoundedCornerShape(4.dp))
                .padding(horizontal = 10.dp, vertical = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            SuitEmblemCanvas(profile.equippedSuit, 38)
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    if (lang == AppLang.EN) "ACTIVE LOADOUT" else "AKTİF EKİPMAN",
                    fontFamily = MonoFamily,
                    fontSize = 8.sp,
                    color = LiminalColors.AmberPhosphor
                )
                Text(
                    text = if (lang == AppLang.EN) profile.equippedSuit.nameEn else profile.equippedSuit.nameTr,
                    fontFamily = MonoFamily,
                    fontWeight = FontWeight.Black,
                    fontSize = 12.5.sp,
                    color = LiminalColors.BoneWhite
                )
                Text(
                    text = if (lang == AppLang.EN) profile.equippedFootprint.nameEn else profile.equippedFootprint.nameTr,
                    fontFamily = MonoFamily,
                    fontSize = 9.sp,
                    color = profile.equippedFootprint.color
                )
            }
            FootprintPreviewStrip(profile.equippedFootprint, widthDp = 140, heightDp = 36)
        }

        // Suits
        Text(
            if (lang == AppLang.EN) "OWNED HAZMAT SUITS (3D)" else "HAZMAT KOSTÜMLERİM (3B)",
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Bold,
            fontSize = 10.sp,
            color = LiminalColors.AmberPhosphor
        )
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            SuitCatalog.items.filter { it.id in profile.unlockedSuitIds }.forEach { suit ->
                val sel = profile.equippedSuitId == suit.id
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(3.dp))
                        .background(if (sel) suit.primary.copy(alpha = 0.22f) else Color(0x88121610))
                        .border(1.dp, if (sel) suit.primary else LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                        .clickable {
                            onUpdateProfile(profile.copy(equippedSuitId = suit.id))
                            onToast(
                                if (lang == AppLang.EN) "3D suit updated: ${suit.nameEn}" else "3B kostüm güncellendi: ${suit.nameTr}",
                                suit.primary
                            )
                        }
                        .padding(horizontal = 10.dp, vertical = 7.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    SuitEmblemCanvas(suit, 26)
                    Text(
                        if (lang == AppLang.EN) suit.nameEn else suit.nameTr,
                        fontFamily = MonoFamily,
                        fontWeight = if (sel) FontWeight.Black else FontWeight.SemiBold,
                        fontSize = 10.sp,
                        color = if (sel) LiminalColors.BoneWhite else LiminalColors.BoneMuted
                    )
                }
            }
        }

        // Footprints
        Text(
            if (lang == AppLang.EN) "OWNED FOOTPRINT TRAILS (3D)" else "AYAK İZİ EFEKTLERİM (3B)",
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Bold,
            fontSize = 10.sp,
            color = LiminalColors.PhosphorCyan
        )
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            FootprintCatalog.items.filter { it.id in profile.unlockedFootprintIds }.forEach { fp ->
                val sel = profile.equippedFootprintId == fp.id
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(3.dp))
                        .background(if (sel) fp.color.copy(alpha = 0.20f) else Color(0x88121610))
                        .border(1.dp, if (sel) fp.color else LiminalColors.HairlineSubtle, RoundedCornerShape(3.dp))
                        .clickable {
                            onUpdateProfile(profile.copy(equippedFootprintId = fp.id))
                            onToast(
                                if (lang == AppLang.EN) "3D footprint trail active: ${fp.nameEn}" else "3B ayak izi aktif: ${fp.nameTr}",
                                fp.color
                            )
                        }
                        .padding(horizontal = 10.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    FootprintPreviewStrip(fp, widthDp = 46, heightDp = 24)
                    Text(
                        if (lang == AppLang.EN) fp.nameEn else fp.nameTr,
                        fontFamily = MonoFamily,
                        fontWeight = if (sel) FontWeight.Black else FontWeight.SemiBold,
                        fontSize = 10.sp,
                        color = if (sel) LiminalColors.BoneWhite else LiminalColors.BoneMuted
                    )
                }
            }
        }

        // Banners
        Text(
            if (lang == AppLang.EN) "OWNED OPERATIVE BANNERS" else "OPERATÖR AFİŞLERİM",
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Bold,
            fontSize = 10.sp,
            color = LiminalColors.HazardOrange
        )
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            BannerCatalog.items.filter { it.id in profile.unlockedBannerIds }.forEach { b ->
                val sel = profile.equippedBannerId == b.id
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(3.dp))
                        .background(Brush.horizontalGradient(listOf(b.bgStart, b.bgEnd)))
                        .border(if (sel) 1.5.dp else 0.8.dp, if (sel) b.accent else b.accent.copy(alpha = 0.45f), RoundedCornerShape(3.dp))
                        .clickable {
                            onUpdateProfile(profile.copy(equippedBannerId = b.id))
                            onToast(
                                if (lang == AppLang.EN) "Banner equipped: ${b.nameEn}" else "Afiş kuşanıldı: ${b.nameTr}",
                                b.accent
                            )
                        }
                        .padding(horizontal = 10.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Icon(Icons.Rounded.Flag, contentDescription = null, tint = b.accent, modifier = Modifier.size(13.dp))
                    Text(if (lang == AppLang.EN) b.nameEn else b.nameTr, fontFamily = MonoFamily, fontSize = 9.5.sp, color = LiminalColors.BoneWhite)
                }
            }
        }
    }
}

@Composable
private fun BattlePassTabContent(
    profile: PlayerProfileState,
    lang: AppLang,
    onUpdateProfile: (PlayerProfileState) -> Unit,
    onToast: (String, Color) -> Unit
) {
    val tier = profile.currentPassTier
    val xpInTier = profile.seasonXp % BattlePassCatalog.SEASON_XP_PER_TIER
    val frac = if (tier >= BattlePassCatalog.tiers.size) 1f
    else (xpInTier.toFloat() / BattlePassCatalog.SEASON_XP_PER_TIER.toFloat()).coerceIn(0f, 1f)

    fun grantReward(state: PlayerProfileState, reward: PassReward, isPremium: Boolean, tierNum: Int): PlayerProfileState {
        var next = when (reward.kind) {
            RewardKind.CREDITS -> state.copy(almondCredits = state.almondCredits + reward.amountBp)
            RewardKind.SUIT -> state.copy(unlockedSuitIds = state.unlockedSuitIds + reward.itemId)
            RewardKind.FOOTPRINT -> state.copy(unlockedFootprintIds = state.unlockedFootprintIds + reward.itemId)
            RewardKind.BANNER -> state.copy(unlockedBannerIds = state.unlockedBannerIds + reward.itemId)
        }
        next = if (isPremium) {
            next.copy(claimedPremiumTiers = next.claimedPremiumTiers + tierNum)
        } else {
            next.copy(claimedFreeTiers = next.claimedFreeTiers + tierNum)
        }
        return next
    }

    Column(
        modifier = Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(8.dp)
    ) {
        // Season 01 Banner Header
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(4.dp))
                .background(Brush.horizontalGradient(listOf(Color(0xDD30260A), Color(0xCC11140E))))
                .border(1.dp, LiminalColors.AmberPhosphor.copy(alpha = 0.65f), RoundedCornerShape(4.dp))
                .padding(10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    StatusPill(
                        if (lang == AppLang.EN) "SEASON 01" else "SEZON 01",
                        LiminalColors.AmberPhosphor
                    )
                    Text(
                        text = if (lang == AppLang.EN) "YELLOW HALLS" else "SARI KORİDORLAR",
                        fontFamily = MonoFamily,
                        fontWeight = FontWeight.Black,
                        fontSize = 13.sp,
                        letterSpacing = 1.4.sp,
                        color = LiminalColors.BoneWhite
                    )
                }
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(7.dp)
                        .clip(RoundedCornerShape(2.dp))
                        .background(Color(0xAA080A07))
                ) {
                    Box(
                        modifier = Modifier
                            .fillMaxHeight()
                            .fillMaxWidth(frac.coerceAtLeast(0.02f))
                            .background(LiminalColors.AmberPhosphor)
                    )
                }
                Text(
                    text = if (lang == AppLang.EN)
                        "TIER $tier / 20 · $xpInTier / ${BattlePassCatalog.SEASON_XP_PER_TIER} S-XP"
                    else
                        "AŞAMA $tier / 20 · $xpInTier / ${BattlePassCatalog.SEASON_XP_PER_TIER} S-XP",
                    fontFamily = MonoFamily,
                    fontSize = 9.sp,
                    color = LiminalColors.BoneMuted,
                    style = TnumStyle
                )
            }
            if (profile.battlePassPremiumUnlocked) {
                StatusPill(
                    if (lang == AppLang.EN) "PREMIUM ACTIVE" else "PREMİUM AKTİF",
                    LiminalColors.SignalGreen
                )
            } else {
                TacticalButton(
                    text = if (lang == AppLang.EN)
                        "UNLOCK (${BattlePassCatalog.PREMIUM_PREVIEW_COST_BP} BP)"
                    else
                        "PREMİUM AÇ (${BattlePassCatalog.PREMIUM_PREVIEW_COST_BP} BP)",
                    icon = Icons.Rounded.EmojiEvents,
                    accent = LiminalColors.AmberPhosphor,
                    filled = profile.almondCredits >= BattlePassCatalog.PREMIUM_PREVIEW_COST_BP,
                    height = 34.dp,
                    onClick = {
                        if (profile.almondCredits >= BattlePassCatalog.PREMIUM_PREVIEW_COST_BP) {
                            onUpdateProfile(
                                profile.copy(
                                    almondCredits = profile.almondCredits - BattlePassCatalog.PREMIUM_PREVIEW_COST_BP,
                                    battlePassPremiumUnlocked = true
                                )
                            )
                            onToast(
                                if (lang == AppLang.EN) "Season 01 Premium track unlocked with BP!"
                                else "Sezon 01 Premium yolu BP ile açıldı!",
                                LiminalColors.SignalGreen
                            )
                        } else {
                            onToast(
                                if (lang == AppLang.EN)
                                    "Need ${BattlePassCatalog.PREMIUM_PREVIEW_COST_BP} BP (Play Billing launches with Play Console)."
                                else
                                    "${BattlePassCatalog.PREMIUM_PREVIEW_COST_BP} BP gerekli (Play faturalandırma Play Console ile açılacak).",
                                LiminalColors.AmberPhosphor
                            )
                        }
                    }
                )
            }
        }

        // 20-Tier Scrollable Track
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            BattlePassCatalog.tiers.forEach { t: BattlePassTier ->
                val unlocked = tier >= t.tier
                val freeClaimed = t.tier in profile.claimedFreeTiers
                val premClaimed = t.tier in profile.claimedPremiumTiers
                BattlePassTierCard(
                    tier = t,
                    unlocked = unlocked,
                    premiumOwned = profile.battlePassPremiumUnlocked,
                    freeClaimed = freeClaimed,
                    premiumClaimed = premClaimed,
                    lang = lang,
                    onClaimFree = {
                        if (unlocked && !freeClaimed) {
                            val next = grantReward(profile, t.freeReward, false, t.tier)
                            onUpdateProfile(next)
                            val lbl = if (lang == AppLang.EN) t.freeReward.labelEn else t.freeReward.labelTr
                            onToast(
                                if (lang == AppLang.EN) "Claimed Tier ${t.tier}: $lbl" else "Aşama ${t.tier} alındı: $lbl",
                                LiminalColors.SignalGreen
                            )
                        }
                    },
                    onClaimPremium = {
                        if (unlocked && profile.battlePassPremiumUnlocked && !premClaimed) {
                            val next = grantReward(profile, t.premiumReward, true, t.tier)
                            onUpdateProfile(next)
                            val lbl = if (lang == AppLang.EN) t.premiumReward.labelEn else t.premiumReward.labelTr
                            onToast(
                                if (lang == AppLang.EN) "Claimed Premium Tier ${t.tier}: $lbl" else "Premium Aşama ${t.tier} alındı: $lbl",
                                LiminalColors.AmberPhosphor
                            )
                        }
                    }
                )
            }
        }
    }
}

@Composable
private fun BattlePassTierCard(
    tier: BattlePassTier,
    unlocked: Boolean,
    premiumOwned: Boolean,
    freeClaimed: Boolean,
    premiumClaimed: Boolean,
    lang: AppLang,
    onClaimFree: () -> Unit,
    onClaimPremium: () -> Unit
) {
    Column(
        modifier = Modifier
            .width(126.dp)
            .fillMaxHeight(0.95f)
            .clip(RoundedCornerShape(4.dp))
            .background(Color(0xC80F130D))
            .border(
                1.dp,
                if (unlocked) LiminalColors.AmberPhosphor.copy(alpha = 0.72f) else LiminalColors.HairlineSubtle,
                RoundedCornerShape(4.dp)
            )
            .padding(7.dp),
        verticalArrangement = Arrangement.SpaceBetween,
        horizontalAlignment = Alignment.CenterHorizontally
    ) {
        Text(
            text = if (lang == AppLang.EN) "TIER ${tier.tier}" else "AŞAMA ${tier.tier}",
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Black,
            fontSize = 10.sp,
            color = if (unlocked) LiminalColors.AmberPhosphor else LiminalColors.BoneMuted,
            style = TnumStyle
        )
        RewardSlot(
            trackLabel = if (lang == AppLang.EN) "FREE" else "ÜCRETSİZ",
            rewardLabel = if (lang == AppLang.EN) tier.freeReward.labelEn else tier.freeReward.labelTr,
            accent = LiminalColors.PhosphorCyan,
            unlocked = unlocked,
            lockedByPaywall = false,
            claimed = freeClaimed,
            lang = lang,
            modifier = Modifier.weight(1f),
            onClick = onClaimFree
        )
        Spacer(Modifier.height(5.dp))
        RewardSlot(
            trackLabel = "PREMIUM",
            rewardLabel = if (lang == AppLang.EN) tier.premiumReward.labelEn else tier.premiumReward.labelTr,
            accent = LiminalColors.AmberPhosphor,
            unlocked = unlocked,
            lockedByPaywall = !premiumOwned,
            claimed = premiumClaimed,
            lang = lang,
            modifier = Modifier.weight(1f),
            onClick = onClaimPremium
        )
    }
}

@Composable
private fun RewardSlot(
    trackLabel: String,
    rewardLabel: String,
    accent: Color,
    unlocked: Boolean,
    lockedByPaywall: Boolean,
    claimed: Boolean,
    lang: AppLang,
    modifier: Modifier = Modifier,
    onClick: () -> Unit
) {
    val claimable = unlocked && !lockedByPaywall && !claimed
    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(3.dp))
            .background(if (claimable) accent.copy(alpha = 0.20f) else Color(0x88141812))
            .border(
                1.dp,
                when {
                    claimed -> LiminalColors.SignalGreen.copy(alpha = 0.6f)
                    claimable -> accent
                    else -> LiminalColors.HairlineSubtle
                },
                RoundedCornerShape(3.dp)
            )
            .clickable(enabled = claimable, onClick = onClick)
            .padding(6.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.SpaceBetween
    ) {
        Text(trackLabel, fontFamily = MonoFamily, fontSize = 7.5.sp, color = accent.copy(alpha = 0.85f))
        Text(
            text = rewardLabel,
            fontFamily = MonoFamily,
            fontWeight = FontWeight.Bold,
            fontSize = 9.sp,
            color = LiminalColors.BoneWhite,
            textAlign = TextAlign.Center,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
            lineHeight = 11.sp
        )
        when {
            claimed -> Icon(Icons.Rounded.CheckCircle, contentDescription = null, tint = LiminalColors.SignalGreen, modifier = Modifier.size(13.dp))
            lockedByPaywall -> Icon(Icons.Rounded.Lock, contentDescription = null, tint = LiminalColors.BoneFaint, modifier = Modifier.size(12.dp))
            claimable -> Text(
                if (lang == AppLang.EN) "CLAIM" else "AL",
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Black,
                fontSize = 8.5.sp,
                color = accent
            )
            else -> Icon(Icons.Rounded.Lock, contentDescription = null, tint = LiminalColors.BoneFaint, modifier = Modifier.size(12.dp))
        }
    }
}

@Composable
private fun SuitEmblemCanvas(suit: SuitCosmetic, sizeDp: Int) {
    Canvas(modifier = Modifier.size(sizeDp.dp)) {
        val w = size.width
        val h = size.height
        // Helmet dome
        drawCircle(color = suit.primary, radius = w * 0.30f, center = Offset(w * 0.5f, h * 0.34f))
        // Helmet collar ring
        drawRect(color = suit.trim, topLeft = Offset(w * 0.28f, h * 0.52f), size = Size(w * 0.44f, h * 0.08f))
        // Shoulders & torso silhouette
        drawRoundRect(
            color = suit.primary,
            topLeft = Offset(w * 0.14f, h * 0.56f),
            size = Size(w * 0.72f, h * 0.36f),
            cornerRadius = androidx.compose.ui.geometry.CornerRadius(w * 0.16f, w * 0.16f)
        )
        // Curved reflective visor
        drawOval(
            color = suit.trim,
            topLeft = Offset(w * 0.29f, h * 0.22f),
            size = Size(w * 0.42f, h * 0.24f)
        )
        drawOval(
            color = suit.visor,
            topLeft = Offset(w * 0.33f, h * 0.25f),
            size = Size(w * 0.34f, h * 0.17f)
        )
        // Chest harness line
        drawRect(color = suit.trim, topLeft = Offset(w * 0.36f, h * 0.64f), size = Size(w * 0.28f, h * 0.14f))
    }
}

@Composable
fun FootprintPreviewStrip(fp: FootprintCosmetic, widthDp: Int = 80, heightDp: Int = 34) {
    Canvas(
        modifier = Modifier
            .width(widthDp.dp)
            .height(heightDp.dp)
            .clip(RoundedCornerShape(3.dp))
            .background(Color(0xAA070907))
            .border(0.6.dp, fp.color.copy(alpha = 0.4f), RoundedCornerShape(3.dp))
    ) {
        val steps = 4
        for (i in 0 until steps) {
            val t = (i + 0.5f) / steps
            val x = size.width * t
            val y = size.height * (if (i % 2 == 0) 0.38f else 0.64f)
            val alpha = 0.32f + 0.68f * t
            val col = fp.color.copy(alpha = alpha)
            if (fp.glowing) {
                drawCircle(color = fp.color.copy(alpha = alpha * 0.24f), radius = size.height * 0.30f, center = Offset(x, y))
            }
            rotate(degrees = 0f, pivot = Offset(x, y)) {
                drawOval(
                    color = col,
                    topLeft = Offset(x - size.height * 0.16f, y - size.height * 0.12f),
                    size = Size(size.height * 0.22f, size.height * 0.20f)
                )
                drawOval(
                    color = col,
                    topLeft = Offset(x + size.height * 0.08f, y - size.height * 0.09f),
                    size = Size(size.height * 0.12f, size.height * 0.15f)
                )
            }
        }
    }
}
