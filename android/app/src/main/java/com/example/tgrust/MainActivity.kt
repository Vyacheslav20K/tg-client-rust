package com.example.tgrust

import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.Send
import androidx.compose.material.icons.rounded.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject

data class DialogUi(val id: Long, val name: String, val lastMessage: String)
data class MessageUi(val id: Int, val outgoing: Boolean, val text: String)
data class CallUi(
    val active: Boolean = false,
    val direction: String = "idle",
    val peerId: Long = 0,
    val video: Boolean = false,
    val muted: Boolean = false,
    val speaker: Boolean = false,
    val lastError: String = ""
)

private val PixelPurpleDarkScheme = darkColorScheme(
    primary = Color(0xFFD0BCFF),
    onPrimary = Color(0xFF381E72),
    primaryContainer = Color(0xFF4F378B),
    onPrimaryContainer = Color(0xFFEADDFF),
    secondary = Color(0xFFCCC2DC),
    onSecondary = Color(0xFF332D41),
    secondaryContainer = Color(0xFF4A4458),
    onSecondaryContainer = Color(0xFFE8DEF8),
    background = Color(0xFF141218),
    onBackground = Color(0xFFE6E0E9),
    surface = Color(0xFF141218),
    onSurface = Color(0xFFE6E0E9),
    surfaceVariant = Color(0xFF2B2635),
    onSurfaceVariant = Color(0xFFCAC4D0),
    outline = Color(0xFF938F99)
)

@Composable
private fun PixelPurpleTheme(content: @Composable () -> Unit) {
    val context = LocalContext.current
    val scheme = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        dynamicDarkColorScheme(context)
    } else {
        PixelPurpleDarkScheme
    }
    MaterialTheme(
        colorScheme = scheme,
        shapes = Shapes(
            small = RoundedCornerShape(16.dp),
            medium = RoundedCornerShape(24.dp),
            large = RoundedCornerShape(28.dp)
        ),
        content = content
    )
}

class MainActivity : ComponentActivity() {

    external fun coreStatus(sessionDir: String): String
    external fun sendCode(sessionDir: String, apiId: Int, apiHash: String, phone: String): String
    external fun signInCode(code: String): String
    external fun signInPassword(password: String): String
    external fun getDialogsJson(limit: Int): String
    external fun getMessagesJson(chatId: Long, limit: Int): String
    external fun sendMessage(chatId: Long, text: String): String

    external fun saveProxyJson(sessionDir: String, jsonCfg: String): String
    external fun loadProxyJson(sessionDir: String): String
    external fun checkProxy(sessionDir: String): String

    external fun getProfileJson(): String
    external fun updateProfile(firstName: String, lastName: String, about: String): String
    external fun updateUsername(username: String): String
    external fun getGiftsJson(): String

    external fun loadModSettingsJson(sessionDir: String): String
    external fun saveModSettingsJson(sessionDir: String, jsonCfg: String): String
    external fun recordJournalEvent(
        sessionDir: String, chatId: Long, messageId: Int, event: String, text: String, timestampUnix: Long
    ): String
    external fun getJournalJson(sessionDir: String, limit: Int): String

    external fun getCallStateJson(): String
    external fun requestCallJson(peerId: Long, video: Boolean): String
    external fun acceptCallJson(callId: Long, accessHash: Long): String
    external fun discardCallJson(reason: String): String
    external fun setCallAudioFlagsJson(muted: Boolean, speaker: Boolean): String

    companion object {
        init {
            System.loadLibrary("tg_core")
        }
    }

    private fun parseDialogs(json: String): List<DialogUi> {
        val arr = JSONArray(json)
        return List(arr.length()) { i ->
            val obj = arr.getJSONObject(i)
            DialogUi(
                id = obj.getLong("id"),
                name = obj.getString("name"),
                lastMessage = obj.optString("last_message", "")
            )
        }
    }

    private fun parseMessages(json: String): List<MessageUi> {
        val arr = JSONArray(json)
        return List(arr.length()) { i ->
            val obj = arr.getJSONObject(i)
            MessageUi(
                id = obj.getInt("id"),
                outgoing = obj.getBoolean("outgoing"),
                text = obj.getString("text")
            )
        }
    }

    private fun parseCall(json: String): CallUi {
        val obj = JSONObject(json)
        return CallUi(
            active = obj.optBoolean("active", false),
            direction = obj.optString("direction", "idle"),
            peerId = obj.optLong("peer_id", 0L),
            video = obj.optBoolean("video", false),
            muted = obj.optBoolean("muted", false),
            speaker = obj.optBoolean("speaker", false),
            lastError = obj.optString("last_error", "")
        )
    }

    @OptIn(ExperimentalMaterial3Api::class)
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        val sessionDir = filesDir.absolutePath
        val initStatus = coreStatus(sessionDir)

        setContent {
            PixelPurpleTheme {
                var tab by remember { mutableStateOf("auth") }
                var status by remember { mutableStateOf(initStatus) }
                var loading by remember { mutableStateOf(false) }

                var apiIdText by remember { mutableStateOf(BuildConfig.TG_API_ID.toString()) }
                var apiHash by remember { mutableStateOf(BuildConfig.TG_API_HASH) }
                var phone by remember { mutableStateOf("") }
                var code by remember { mutableStateOf("") }
                var password by remember { mutableStateOf("") }

                var dialogs by remember { mutableStateOf<List<DialogUi>>(emptyList()) }
                var activeDialog by remember { mutableStateOf<DialogUi?>(null) }
                var messages by remember { mutableStateOf<List<MessageUi>>(emptyList()) }
                var draft by remember { mutableStateOf("") }

                var firstName by remember { mutableStateOf("") }
                var lastName by remember { mutableStateOf("") }
                var username by remember { mutableStateOf("") }
                var about by remember { mutableStateOf("") }
                var giftsJson by remember { mutableStateOf("[]") }

                var proxyEnabled by remember { mutableStateOf(false) }
                var proxyKind by remember { mutableStateOf("socks5") }
                var proxyHost by remember { mutableStateOf("") }
                var proxyPort by remember { mutableStateOf("1080") }
                var proxyUser by remember { mutableStateOf("") }
                var proxyPass by remember { mutableStateOf("") }
                var proxySecret by remember { mutableStateOf("") }

                var ghostMode by remember { mutableStateOf(false) }
                var streamerMode by remember { mutableStateOf(false) }
                var journalJson by remember { mutableStateOf("[]") }

                var callUi by remember { mutableStateOf(CallUi()) }

                LaunchedEffect(Unit) {
                    runCatching {
                        val p = JSONObject(loadProxyJson(sessionDir))
                        proxyEnabled = p.optBoolean("enabled", false)
                        proxyKind = p.optString("kind", "socks5")
                        proxyHost = p.optString("host", "")
                        proxyPort = p.optInt("port", 1080).toString()
                        proxyUser = p.optString("username", "")
                        proxyPass = p.optString("password", "")
                        proxySecret = p.optString("secret", "")
                    }
                    runCatching {
                        val m = JSONObject(loadModSettingsJson(sessionDir))
                        ghostMode = m.optBoolean("ghost_mode", false)
                        streamerMode = m.optBoolean("streamer_mode", false)
                    }
                }

                fun loadDialogs() {
                    loading = true
                    lifecycleScope.launch {
                        dialogs = withContext(Dispatchers.IO) { parseDialogs(getDialogsJson(40)) }
                        tab = "dialogs"
                        loading = false
                    }
                }

                fun loadMessages(dialog: DialogUi) {
                    activeDialog = dialog
                    loading = true
                    lifecycleScope.launch {
                        messages = withContext(Dispatchers.IO) { parseMessages(getMessagesJson(dialog.id, 50)) }
                        tab = "chat"
                        loading = false
                    }
                }

                fun loadProfile() {
                    loading = true
                    lifecycleScope.launch {
                        val profRaw = withContext(Dispatchers.IO) { getProfileJson() }
                        val gRaw = withContext(Dispatchers.IO) { getGiftsJson() }
                        runCatching {
                            val o = JSONObject(profRaw)
                            firstName = o.optString("first_name", "")
                            lastName = o.optString("last_name", "")
                            username = o.optString("username", "")
                            about = o.optString("about", "")
                        }
                        giftsJson = gRaw
                        loading = false
                    }
                }

                Scaffold(
                    containerColor = MaterialTheme.colorScheme.background,
                    topBar = {
                        when (tab) {
                            "chat" -> TopAppBar(
                                navigationIcon = {
                                    IconButton(onClick = { tab = "dialogs" }) {
                                        Icon(Icons.AutoMirrored.Rounded.ArrowBack, contentDescription = "Назад")
                                    }
                                },
                                title = { Text(activeDialog?.name ?: "Чат", maxLines = 1, overflow = TextOverflow.Ellipsis) },
                                actions = {
                                    IconButton(onClick = {
                                        val id = activeDialog?.id ?: return@IconButton
                                        callUi = parseCall(requestCallJson(id, false))
                                    }) { Icon(Icons.Rounded.Call, contentDescription = "Звонок") }
                                    IconButton(onClick = {
                                        val id = activeDialog?.id ?: return@IconButton
                                        callUi = parseCall(requestCallJson(id, true))
                                    }) { Icon(Icons.Rounded.Videocam, contentDescription = "Видео") }
                                }
                            )
                            else -> TopAppBar(
                                title = { Text("TG Rust", fontWeight = FontWeight.SemiBold) },
                                actions = {
                                    if (tab == "dialogs") {
                                        FilledTonalIconButton(onClick = { loadDialogs() }) {
                                            Icon(Icons.Rounded.Refresh, contentDescription = "Обновить")
                                        }
                                    }
                                }
                            )
                        }
                    },
                    bottomBar = {
                        if (tab != "auth" && tab != "chat") {
                            NavigationBar {
                                NavigationBarItem(
                                    selected = tab == "dialogs",
                                    onClick = { loadDialogs() },
                                    icon = { Icon(Icons.Rounded.ChatBubble, contentDescription = null) },
                                    label = { Text("Чаты") }
                                )
                                NavigationBarItem(
                                    selected = tab == "profile",
                                    onClick = { tab = "profile"; loadProfile() },
                                    icon = { Icon(Icons.Rounded.Person, contentDescription = null) },
                                    label = { Text("Профиль") }
                                )
                                NavigationBarItem(
                                    selected = tab == "proxy",
                                    onClick = { tab = "proxy" },
                                    icon = { Icon(Icons.Rounded.VpnLock, contentDescription = null) },
                                    label = { Text("Прокси") }
                                )
                                NavigationBarItem(
                                    selected = tab == "mod",
                                    onClick = {
                                        tab = "mod"
                                        journalJson = getJournalJson(sessionDir, 50)
                                    },
                                    icon = { Icon(Icons.Rounded.Shield, contentDescription = null) },
                                    label = { Text("Мод") }
                                )
                            }
                        }
                    }
                ) { innerPadding ->
                    Box(modifier = Modifier.fillMaxSize().padding(innerPadding)) {
                        when (tab) {
                            "auth" -> Column(
                                modifier = Modifier.fillMaxSize().padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(10.dp)
                            ) {
                                Surface(shape = RoundedCornerShape(24.dp), color = MaterialTheme.colorScheme.primaryContainer) {
                                    Row(Modifier.padding(14.dp), verticalAlignment = Alignment.CenterVertically) {
                                        Icon(Icons.Rounded.Lock, null)
                                        Spacer(Modifier.width(10.dp))
                                        Text(status)
                                    }
                                }
                                OutlinedTextField(apiIdText, { apiIdText = it }, label = { Text("API ID") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                                OutlinedTextField(apiHash, { apiHash = it }, label = { Text("API Hash") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                                OutlinedTextField(phone, { phone = it }, label = { Text("Телефон") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                                Button(
                                    enabled = !loading, shape = CircleShape, modifier = Modifier.fillMaxWidth(),
                                    onClick = {
                                        val id = apiIdText.trim().toIntOrNull() ?: return@Button
                                        loading = true
                                        lifecycleScope.launch {
                                            val res = withContext(Dispatchers.IO) { sendCode(sessionDir, id, apiHash.trim(), phone.trim()) }
                                            status = res
                                            loading = false
                                            if (res == "ALREADY_AUTHORIZED") loadDialogs()
                                        }
                                    }
                                ) { Text("Отправить код") }
                                OutlinedTextField(code, { code = it }, label = { Text("Код") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                                FilledTonalButton(
                                    enabled = !loading, shape = CircleShape, modifier = Modifier.fillMaxWidth(),
                                    onClick = {
                                        loading = true
                                        lifecycleScope.launch {
                                            val res = withContext(Dispatchers.IO) { signInCode(code.trim()) }
                                            status = res; loading = false; if (res == "OK") loadDialogs()
                                        }
                                    }
                                ) { Text("Войти по коду") }
                                OutlinedTextField(
                                    password, { password = it }, label = { Text("2FA пароль") }, singleLine = true,
                                    visualTransformation = PasswordVisualTransformation(), modifier = Modifier.fillMaxWidth()
                                )
                                FilledTonalButton(
                                    enabled = !loading, shape = CircleShape, modifier = Modifier.fillMaxWidth(),
                                    onClick = {
                                        loading = true
                                        lifecycleScope.launch {
                                            val res = withContext(Dispatchers.IO) { signInPassword(password) }
                                            status = res; loading = false; if (res == "OK") loadDialogs()
                                        }
                                    }
                                ) { Text("Войти с 2FA") }
                            }

                            "dialogs" -> LazyColumn(contentPadding = PaddingValues(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                items(dialogs) { d ->
                                    Surface(
                                        shape = RoundedCornerShape(24.dp),
                                        color = MaterialTheme.colorScheme.surfaceContainerHigh,
                                        modifier = Modifier.fillMaxWidth().clip(RoundedCornerShape(24.dp)).clickable { loadMessages(d) }
                                    ) {
                                        Row(Modifier.padding(14.dp), verticalAlignment = Alignment.CenterVertically) {
                                            Box(Modifier.size(48.dp).clip(CircleShape).background(MaterialTheme.colorScheme.primaryContainer), contentAlignment = Alignment.Center) {
                                                Text(d.name.take(1).uppercase(), fontWeight = FontWeight.Bold)
                                            }
                                            Spacer(Modifier.width(12.dp))
                                            Column {
                                                Text(d.name, style = MaterialTheme.typography.titleMedium)
                                                if (d.lastMessage.isNotBlank()) Text(d.lastMessage, maxLines = 1, overflow = TextOverflow.Ellipsis, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                            }
                                        }
                                    }
                                }
                            }

                            "chat" -> Column(Modifier.fillMaxSize()) {
                                LazyColumn(Modifier.weight(1f).fillMaxWidth(), contentPadding = PaddingValues(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                    items(messages) { m ->
                                        Row(Modifier.fillMaxWidth(), horizontalArrangement = if (m.outgoing) Arrangement.End else Arrangement.Start) {
                                            Surface(
                                                shape = RoundedCornerShape(20.dp),
                                                color = if (m.outgoing) MaterialTheme.colorScheme.primaryContainer else MaterialTheme.colorScheme.surfaceContainerHigh
                                            ) { Text(m.text, Modifier.padding(horizontal = 14.dp, vertical = 10.dp)) }
                                        }
                                    }
                                }
                                Row(Modifier.fillMaxWidth().padding(12.dp).navigationBarsPadding(), verticalAlignment = Alignment.CenterVertically) {
                                    OutlinedTextField(draft, { draft = it }, placeholder = { Text("Сообщение") }, singleLine = true, shape = CircleShape, modifier = Modifier.weight(1f))
                                    Spacer(Modifier.width(8.dp))
                                    FilledIconButton(
                                        enabled = draft.isNotBlank() && activeDialog != null && !loading,
                                        onClick = {
                                            val target = activeDialog ?: return@FilledIconButton
                                            val txt = draft.trim(); draft = ""
                                            lifecycleScope.launch {
                                                val res = withContext(Dispatchers.IO) { sendMessage(target.id, txt) }
                                                if (res == "OK") loadMessages(target) else status = res
                                            }
                                        }
                                    ) { Icon(Icons.AutoMirrored.Rounded.Send, contentDescription = "Отправить") }
                                }
                            }

                            "profile" -> Column(Modifier.fillMaxSize().padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                OutlinedTextField(firstName, { firstName = it }, label = { Text("Имя") }, modifier = Modifier.fillMaxWidth())
                                OutlinedTextField(lastName, { lastName = it }, label = { Text("Фамилия") }, modifier = Modifier.fillMaxWidth())
                                OutlinedTextField(username, { username = it }, label = { Text("Username") }, modifier = Modifier.fillMaxWidth())
                                OutlinedTextField(about, { about = it }, label = { Text("О себе") }, modifier = Modifier.fillMaxWidth())
                                Button(
                                    shape = CircleShape, modifier = Modifier.fillMaxWidth(),
                                    onClick = {
                                        val r1 = updateProfile(firstName.trim(), lastName.trim(), about.trim())
                                        val r2 = if (username.isNotBlank()) updateUsername(username.trim()) else "OK"
                                        status = "$r1 / $r2"
                                    }
                                ) { Text("Сохранить профиль") }
                                Surface(shape = RoundedCornerShape(24.dp), color = MaterialTheme.colorScheme.surfaceContainerHigh, modifier = Modifier.fillMaxWidth()) {
                                    Column(Modifier.padding(14.dp)) {
                                        Text("Подарки (Star Gifts)", fontWeight = FontWeight.SemiBold)
                                        Text(giftsJson, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                }
                                Text(status, color = MaterialTheme.colorScheme.primary)
                            }

                            "proxy" -> Column(Modifier.fillMaxSize().padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                                    Text("Включить прокси")
                                    Switch(checked = proxyEnabled, onCheckedChange = { proxyEnabled = it })
                                }
                                OutlinedTextField(proxyKind, { proxyKind = it }, label = { Text("Тип (socks5 / http / mtproto)") }, modifier = Modifier.fillMaxWidth())
                                OutlinedTextField(proxyHost, { proxyHost = it }, label = { Text("Host") }, modifier = Modifier.fillMaxWidth())
                                OutlinedTextField(proxyPort, { proxyPort = it }, label = { Text("Port") }, modifier = Modifier.fillMaxWidth())
                                OutlinedTextField(proxyUser, { proxyUser = it }, label = { Text("Логин") }, modifier = Modifier.fillMaxWidth())
                                OutlinedTextField(proxyPass, { proxyPass = it }, label = { Text("Пароль") }, modifier = Modifier.fillMaxWidth())
                                OutlinedTextField(proxySecret, { proxySecret = it }, label = { Text("Secret (MTProto)") }, modifier = Modifier.fillMaxWidth())
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    Button(
                                        shape = CircleShape, modifier = Modifier.weight(1f),
                                        onClick = {
                                            val cfg = JSONObject().apply {
                                                put("enabled", proxyEnabled)
                                                put("kind", proxyKind.trim())
                                                put("host", proxyHost.trim())
                                                put("port", proxyPort.trim().toIntOrNull() ?: 1080)
                                                put("username", proxyUser)
                                                put("password", proxyPass)
                                                put("secret", proxySecret.trim())
                                            }.toString()
                                            status = saveProxyJson(sessionDir, cfg)
                                        }
                                    ) { Text("Сохранить") }
                                    FilledTonalButton(
                                        shape = CircleShape, modifier = Modifier.weight(1f),
                                        onClick = { status = checkProxy(sessionDir) }
                                    ) { Text("Проверить") }
                                }
                                Text(status, color = MaterialTheme.colorScheme.primary)
                            }

                            "mod" -> Column(Modifier.fillMaxSize().padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                                    Text("Ghost Mode"); Switch(ghostMode, { ghostMode = it })
                                }
                                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                                    Text("Streamer Mode"); Switch(streamerMode, { streamerMode = it })
                                }
                                Button(
                                    shape = CircleShape, modifier = Modifier.fillMaxWidth(),
                                    onClick = {
                                        val cfg = JSONObject().apply {
                                            put("ghost_mode", ghostMode)
                                            put("hide_read_receipts", ghostMode)
                                            put("hide_typing", ghostMode)
                                            put("hide_online", ghostMode)
                                            put("anti_recall", true)
                                            put("keep_edit_history", true)
                                            put("streamer_mode", streamerMode)
                                            put("hide_phone_in_ui", streamerMode)
                                            put("hide_all_chats_folder", false)
                                            put("keyword_filters", JSONArray())
                                        }.toString()
                                        status = saveModSettingsJson(sessionDir, cfg)
                                    }
                                ) { Text("Сохранить мод") }
                                Surface(shape = RoundedCornerShape(24.dp), color = MaterialTheme.colorScheme.surfaceContainerHigh, modifier = Modifier.fillMaxWidth()) {
                                    Column(Modifier.padding(14.dp)) {
                                        Text("Журнал удалённых/изменённых", fontWeight = FontWeight.SemiBold)
                                        Text(journalJson, maxLines = 8, overflow = TextOverflow.Ellipsis)
                                    }
                                }
                            }
                        }

                        if (callUi.active) {
                            Surface(
                                color = MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.96f),
                                modifier = Modifier.fillMaxSize()
                            ) {
                                Column(
                                    Modifier.fillMaxSize().padding(24.dp),
                                    verticalArrangement = Arrangement.SpaceBetween,
                                    horizontalAlignment = Alignment.CenterHorizontally
                                ) {
                                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                                        Text(if (callUi.video) "Видеозвонок" else "Звонок", style = MaterialTheme.typography.headlineSmall)
                                        Text("Peer: ${callUi.peerId} • ${callUi.direction}")
                                        if (callUi.lastError.isNotBlank()) Text(callUi.lastError, color = MaterialTheme.colorScheme.onPrimaryContainer)
                                    }
                                    Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                                        FilledTonalIconButton(onClick = {
                                            callUi = parseCall(setCallAudioFlagsJson(!callUi.muted, callUi.speaker))
                                        }) { Icon(if (callUi.muted) Icons.Rounded.MicOff else Icons.Rounded.Mic, null) }
                                        FilledTonalIconButton(onClick = {
                                            callUi = parseCall(setCallAudioFlagsJson(callUi.muted, !callUi.speaker))
                                        }) { Icon(Icons.Rounded.VolumeUp, null) }
                                        FilledIconButton(
                                            colors = IconButtonDefaults.filledIconButtonColors(containerColor = MaterialTheme.colorScheme.error),
                                            onClick = { callUi = parseCall(discardCallJson("hangup")) }
                                        ) { Icon(Icons.Rounded.CallEnd, null) }
                                    }
                                }
                            }
                        }

                        if (loading) {
                            LinearProgressIndicator(Modifier.fillMaxWidth().align(Alignment.TopCenter))
                        }
                    }
                }
            }
        }
    }
}
