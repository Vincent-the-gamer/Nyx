<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

const canvas = ref<HTMLCanvasElement | null>(null)

type Mote = {
  bx: number
  by: number
  sx: number
  sy: number
  twinkle: number
  depth: number
}

const COUNT = 88
const LINK_DISTANCE = 165

function fract(value: number) {
  return value - Math.floor(value)
}

function makeMotes(): Mote[] {
  const motes: Mote[] = []
  for (let i = 0; i < COUNT; i += 1) {
    const seed = Math.sin(i * 12.9898 + 4.1414) * 43758.547
    const seed2 = Math.sin(i * 78.233 + 1.3) * 24634.634
    const seed3 = Math.sin(i * 39.425 + 7.7) * 19021.17
    const seed4 = Math.sin(i * 93.989 + 2.1) * 51293.77
    motes.push({
      bx: fract(seed),
      by: fract(seed2),
      sx: 0.0028 + fract(seed3) * 0.0036,
      sy: 0.0018 + fract(seed4) * 0.0026,
      twinkle: i * 1.77,
      depth: 0.35 + fract(seed4) * 0.65,
    })
  }
  return motes
}

function tri(value: number) {
  const p = fract(value)
  return p < 0.5 ? p * 2 : 2 - p * 2
}

onMounted(() => {
  const el = canvas.value
  if (!el) return
  const ctx = el.getContext('2d')
  if (!ctx) return

  const motes = makeMotes()
  const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)')
  let width = window.innerWidth
  let height = window.innerHeight
  let dpr = Math.min(window.devicePixelRatio || 1, 2)
  let frame = 0
  let started = performance.now()

  const resize = () => {
    width = window.innerWidth
    height = window.innerHeight
    dpr = Math.min(window.devicePixelRatio || 1, 2)
    el.width = Math.max(1, Math.round(width * dpr))
    el.height = Math.max(1, Math.round(height * dpr))
    if (reduceMotion.matches) draw(11)
  }

  const draw = (seconds: number) => {
    const time = seconds
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    ctx.clearRect(0, 0, width, height)

    // Soft violet grounds, drifting slowly like Nyx's midnight background.
    const c2x = width * (0.86 + 0.025 * Math.sin(time * 0.08))
    const c2y = height * (0.86 + 0.02 * Math.cos(time * 0.07))
    const glow2 = ctx.createRadialGradient(c2x, c2y, 0, c2x, c2y, Math.min(560, width * 0.45))
    glow2.addColorStop(0, 'rgba(228, 112, 245, 0.11)')
    glow2.addColorStop(0.45, 'rgba(169, 112, 255, 0.05)')
    glow2.addColorStop(1, 'rgba(169, 112, 255, 0)')
    ctx.fillStyle = glow2
    ctx.fillRect(0, 0, width, height)

    const c1x = width * (0.12 + 0.025 * Math.cos(time * 0.06))
    const c1y = height * (-0.06 + 0.02 * Math.sin(time * 0.07))
    const glow1 = ctx.createRadialGradient(c1x, c1y, 0, c1x, c1y, Math.min(600, width * 0.48))
    glow1.addColorStop(0, 'rgba(108, 124, 255, 0.10)')
    glow1.addColorStop(0.5, 'rgba(108, 124, 255, 0.035)')
    glow1.addColorStop(1, 'rgba(108, 124, 255, 0)')
    ctx.fillStyle = glow1
    ctx.fillRect(0, 0, width, height)

    const points = motes.map((mote, index) => {
      const x = tri(mote.bx + time * mote.sx) * width
      const y = tri(mote.by + time * mote.sy) * height
      const twinkle = 0.5 + 0.5 * Math.sin(time * 1.15 + mote.twinkle)
      return { x, y, twinkle, depth: mote.depth, index }
    })

    // Quiet constellation links.
    ctx.lineWidth = 0.7
    for (let i = 0; i < points.length; i += 1) {
      const a = points[i]
      for (let j = i + 1; j < points.length; j += 1) {
        const b = points[j]
        const dx = a.x - b.x
        const dy = a.y - b.y
        const distance = Math.hypot(dx, dy)
        if (distance >= LINK_DISTANCE) continue
        const alpha = ((1 - distance / LINK_DISTANCE) * (24 + 10 * a.twinkle)) / 255
        ctx.strokeStyle = `rgba(108, 124, 255, ${alpha.toFixed(3)})`
        ctx.beginPath()
        ctx.moveTo(a.x, a.y)
        ctx.lineTo(b.x, b.y)
        ctx.stroke()
      }
    }

    for (const point of points) {
      const color =
        point.index % 6 === 0
          ? '228, 112, 245'
          : point.index % 6 === 1
            ? '108, 124, 255'
            : '218, 212, 255'
      const radius = 0.8 + point.depth * 0.8 + point.twinkle * 1.25
      const alpha = (34 + point.depth * 38 + point.twinkle * 92) / 255

      if (point.index % 9 === 0) {
        const glowAlpha = (10 + point.twinkle * 16) / 255
        ctx.fillStyle = `rgba(${color}, ${glowAlpha.toFixed(3)})`
        ctx.beginPath()
        ctx.arc(point.x, point.y, radius * 4.2, 0, Math.PI * 2)
        ctx.fill()
      }

      ctx.fillStyle = `rgba(${color}, ${alpha.toFixed(3)})`
      ctx.beginPath()
      ctx.arc(point.x, point.y, radius, 0, Math.PI * 2)
      ctx.fill()
    }
  }

  const tick = (now: number) => {
    draw((now - started) / 1000)
    frame = requestAnimationFrame(tick)
  }

  const start = () => {
    cancelAnimationFrame(frame)
    if (reduceMotion.matches || document.hidden) {
      draw(11)
      return
    }
    started = performance.now()
    frame = requestAnimationFrame(tick)
  }

  const onVisibility = () => {
    if (document.hidden) {
      cancelAnimationFrame(frame)
    } else {
      start()
    }
  }

  resize()
  start()
  window.addEventListener('resize', resize)
  document.addEventListener('visibilitychange', onVisibility)
  reduceMotion.addEventListener('change', start)

  onBeforeUnmount(() => {
    cancelAnimationFrame(frame)
    window.removeEventListener('resize', resize)
    document.removeEventListener('visibilitychange', onVisibility)
    reduceMotion.removeEventListener('change', start)
  })
})
</script>

<template>
  <canvas ref="canvas" id="nyx-bg-fx" aria-hidden="true" />
</template>
