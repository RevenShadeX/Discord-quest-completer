<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";

type Game = { id: string; name: string; executable: string; pid: number | null; added: number };
const games = ref<Game[]>([]);
const search = ref("");
const activeTab = ref<"library" | "about">("library");
const notice = ref("Ready");
const busy = ref(false);
const filtered = computed(() => games.value.filter(g => g.name.toLowerCase().includes(search.value.toLowerCase())));
const running = computed(() => games.value.filter(g => g.pid !== null).length);
let poll: number | undefined;

function save() { localStorage.setItem("rsx-games", JSON.stringify(games.value)); }
function load() {
  try {
    const data: unknown = JSON.parse(localStorage.getItem("rsx-games") || "[]");
    if (Array.isArray(data)) {
      games.value = data.filter((g): g is Game => !!g && typeof g.id === "string" && typeof g.name === "string" && typeof g.executable === "string")
        .map(g => ({ ...g, pid: null }));
    }
  } catch { games.value = []; }
}
watch(games, save, { deep: true });

async function addGame() {
  try {
    const selected = await open({ multiple: false, directory: false, filters: [{ name: "Windows executable", extensions: ["exe"] }] });
    if (typeof selected !== "string") return;
    const name = selected.split(/[\\/]/).pop()?.replace(/\.exe$/i, "") || "New game";
    if (games.value.some(g => g.executable.toLowerCase() === selected.toLowerCase())) {
      notice.value = "That executable is already in your library."; return;
    }
    games.value.push({ id: crypto.randomUUID(), name, executable: selected, pid: null, added: Date.now() });
    notice.value = name + " added to library.";
  } catch (error) { notice.value = "File selection failed: " + String(error); }
}
async function launch(game: Game) {
  if (busy.value || game.pid !== null) return;
  busy.value = true;
  try {
    const pid = await invoke<number>("launch_game", { executable: game.executable });
    game.pid = pid;
    notice.value = game.name + " launched — PID " + pid;
  } catch (error) { notice.value = String(error); }
  finally { busy.value = false; }
}
async function stop(game: Game) {
  if (game.pid === null) return;
  try {
    await invoke("stop_game", { pid: game.pid });
    game.pid = null;
    notice.value = game.name + " stopped.";
  } catch (error) { notice.value = String(error); }
}
function remove(game: Game) {
  if (game.pid !== null) return;
  games.value = games.value.filter(g => g.id !== game.id);
  notice.value = game.name + " removed.";
}
async function refresh() {
  for (const game of games.value) {
    if (game.pid !== null) {
      try {
        const alive = await invoke<boolean>("check_game", { pid: game.pid });
        if (!alive) game.pid = null;
      } catch { game.pid = null; }
    }
  }
}
onMounted(() => { load(); poll = window.setInterval(() => { void refresh(); }, 3000); });
onUnmounted(() => { if (poll !== undefined) window.clearInterval(poll); });
</script>

<template>
<div class="shell">
  <aside class="sidebar">
    <div class="brand"><img src="/logo.svg" alt="RevenShadeX emblem"><div><b>REVEN<span>SHADE</span>X</b><small>QUEST COMPLETER</small></div></div>
    <div class="side-label">WORKSPACE</div>
    <button class="nav" :class="{ active: activeTab === 'library' }" @click="activeTab = 'library'"><span class="nav-icon">▦</span> Game library <i>{{ games.length }}</i></button>
    <button class="nav" :class="{ active: activeTab === 'about' }" @click="activeTab = 'about'"><span class="nav-icon">◈</span> About</button>
    <div class="sidebar-bottom"><div class="status-dot"></div><span>LOCAL SESSION</span><small>v1.0.0</small></div>
  </aside>
  <main class="main">
    <header><div><div class="eyebrow">REVENShadeX / DESKTOP</div><h1>{{ activeTab === 'library' ? 'Game library' : 'About this app' }}</h1><p>{{ activeTab === 'library' ? 'Launch and manage your installed games.' : 'A personal desktop utility by RevenShadeX.' }}</p></div><button class="add-btn" @click="addGame" :disabled="activeTab !== 'library'">＋ ADD GAME</button></header>
    <section v-if="activeTab === 'library'">
      <div class="stats"><div class="stat"><small>IN LIBRARY</small><strong>{{ games.length.toString().padStart(2, '0') }}</strong></div><div class="stat"><small>RUNNING NOW</small><strong class="red">{{ running.toString().padStart(2, '0') }}</strong></div><div class="stat"><small>PLATFORM</small><strong class="platform">WINDOWS</strong></div></div>
      <div class="toolbar"><div class="section-title">YOUR GAMES <span>{{ filtered.length }} ITEMS</span></div><input v-model="search" placeholder="Search your library..." aria-label="Search games"></div>
      <div v-if="games.length === 0" class="empty"><div class="empty-mark">＋</div><h2>Your library is empty</h2><p>Add a real game executable to start managing your games here.</p><button class="add-btn" @click="addGame">ADD YOUR FIRST GAME</button></div>
      <div v-else-if="filtered.length === 0" class="empty"><h2>No matching games</h2><p>Try a different search term.</p></div>
      <div v-else class="game-grid">
        <article v-for="game in filtered" :key="game.id" class="game-card">
          <div class="card-top"><div class="game-art"><img src="/logo.svg" alt=""></div><div class="game-meta"><h3>{{ game.name }}</h3><small :title="game.executable">{{ game.executable }}</small></div><span class="pill" :class="{ live: game.pid !== null }">{{ game.pid !== null ? 'RUNNING' : 'READY' }}</span></div>
          <div class="card-bottom"><span>{{ game.pid !== null ? 'PROCESS ACTIVE' : 'LOCAL EXECUTABLE' }}</span><div><button v-if="game.pid === null" class="play" :disabled="busy" @click="launch(game)">▶ LAUNCH</button><button v-else class="stop" @click="stop(game)">■ STOP</button><button v-if="game.pid === null" class="remove" title="Remove game" @click="remove(game)">×</button></div></div>
        </article>
      </div>
    </section>
    <section v-else class="about-panel"><div class="about-logo"><img src="/logo.svg" alt="RevenShadeX"></div><h2>REVEN<span>SHADE</span>X</h2><p>A lightweight Windows game library and launcher. Add your installed games, launch the real executable, and manage active sessions from one place.</p><div class="about-warning"><b>Quest transparency</b><br>This application does not spoof game processes or fake Discord activity. It cannot force or falsify Discord Quest progress. Quest eligibility is controlled by Discord.</div><small>INDEPENDENT PROJECT · NOT AFFILIATED WITH DISCORD</small></section>
    <footer><span>© 2026 REVENShadeX</span><span class="footer-status"><i></i>{{ notice }}</span><span>BUILT FOR WINDOWS</span></footer>
  </main>
</div>
</template>
