#!/usr/bin/env node
import { readFileSync, readdirSync } from 'node:fs'
const want = +(process.argv[2] || 500)
const maxMs = +(process.argv[3] || 22000)
const hz = 100
const pids = readdirSync('/proc').filter(p => /^\d+$/.test(p)).filter(p => {
  try { return readFileSync(`/proc/${p}/cmdline`, 'utf8').includes('discord/app-') } catch { return false }
})
const ticks = () => pids.reduce((t, p) => {
  try { const f = readFileSync(`/proc/${p}/stat`, 'utf8').split(') ')[1].split(' '); return t + +f[11] + +f[12] } catch { return t }
}, 0)
const mem = () => pids.reduce((m, p) => {
  try {
    const s = readFileSync(`/proc/${p}/smaps_rollup`, 'utf8')
    m.rss += +s.match(/^Rss:\s+(\d+)/m)[1]; m.pss += +s.match(/^Pss:\s+(\d+)/m)[1]
  } catch {}
  return m
}, { rss: 0, pss: 0 })
const targets = await (await fetch('http://127.0.0.1:9222/json/list')).json()
const page = targets.find(t => t.type === 'page' && /^https:\/\/(\w+\.)?discord\.com\//.test(t.url))
if (!page) { console.error('no Discord page on CDP'); process.exit(1) }
const ws = new WebSocket(page.webSocketDebuggerUrl)
await new Promise((r, j) => { ws.onopen = r; ws.onerror = j })
let id = 0; const pending = new Map(); const bad = []
ws.onmessage = e => {
  const m = JSON.parse(e.data)
  if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id) }
  if (m.method === 'Network.requestWillBeSent' && m.params.request.method !== 'GET') bad.push(m.params.request.method + ' ' + new URL(m.params.request.url).pathname.replace(/\d{6,}/g, ':id'))
}
const send = (method, params = {}) => new Promise((r, j) => {
  const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params }))
  setTimeout(() => { if (pending.has(i)) { pending.delete(i); j(new Error('timeout ' + method)) } }, 5000)
})
const ev = async expr => {
  const r = await send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true, timeout: 4500 })
  if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.text)
  return r.result?.result?.value
}
const sc = 'document.querySelector("[class*=messagesWrapper] [class*=scroller]")'
const state = () => ev(`({route: location.pathname, active: document.activeElement && (document.activeElement.id || document.activeElement.className), st: ${sc}?.scrollTop, sh: ${sc}?.scrollHeight, ch: ${sc}?.clientHeight})`)
await send('Network.enable')
const s0 = await state()
if (s0.st == null) { console.error('no message scroller in the current view'); process.exit(1) }
const atBottom = s0.st + s0.ch >= s0.sh - 4
const m0 = mem()
await ev(`(() => {
  const s = ${sc}; const seen = new Set(); const ft = []; let last = performance.now(); const t0 = last
  const st = window.__phxBench = { done: false, ft, seen: 0, ms: 0 }
  const step = now => {
    if (st.done) return
    ft.push(now - last); last = now
    for (const li of s.querySelectorAll('li[id^=chat-messages]')) seen.add(li.id)
    st.seen = seen.size; st.ms = now - t0
    if (seen.size >= ${want} || now - t0 > ${maxMs} || location.pathname !== ${JSON.stringify(s0.route)}) { st.done = true; return }
    s.scrollTop = Math.max(0, s.scrollTop - 400)
    requestAnimationFrame(step)
  }
  requestAnimationFrame(step)
  return true
})()`)
const c0 = ticks(); const w0 = Date.now()
let st
for (;;) {
  await new Promise(r => setTimeout(r, 250))
  if (bad.some(b => /channels|settings|users/.test(b))) await ev('__phxBench.done = true')
  st = await ev('({done: __phxBench.done, seen: __phxBench.seen, ms: __phxBench.ms})')
  if (st.done) break
}
const cpu = 100 * (ticks() - c0) / hz / ((Date.now() - w0) / 1000)
const m1 = mem()
const ft = await ev('__phxBench.ft.slice(1)')
const s1 = await state()
const userMoved = s1.route !== s0.route
if (!userMoved && atBottom) await ev(`(() => { const s = ${sc}; s.scrollTop = s.scrollHeight; return true })()`)
else if (!userMoved) await ev(`(() => { const s = ${sc}; s.scrollTop = ${s0.st}; return true })()`)
await ev('delete window.__phxBench')
ft.sort((a, b) => a - b)
const q = p => ft[Math.min(ft.length - 1, Math.floor(ft.length * p))].toFixed(2)
console.log(JSON.stringify({
  messages_seen: st.seen, scroll_ms: Math.round(st.ms), frames: ft.length,
  frame_ms_p50: +q(0.5), frame_ms_p95: +q(0.95), fps_mean: +(1000 * ft.length / st.ms).toFixed(1),
  cpu_pct_during_scroll: +cpu.toFixed(1), procs: pids.length,
  rss_mib_before: +(m0.rss / 1024).toFixed(0), pss_mib_before: +(m0.pss / 1024).toFixed(0),
  rss_mib_after: +(m1.rss / 1024).toFixed(0), pss_mib_after: +(m1.pss / 1024).toFixed(0),
  user_moved: userMoved, non_get_requests: bad,
}))
ws.close()
