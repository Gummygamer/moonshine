/**
 * Opening film of the launcher, about three seconds.
 *
 * Solid chrome when the graphics card can draw it (logo3d.ts): it ends exactly
 * on the logo of the page. Where WebGL2 is missing, the same logo is written by
 * hand, one stroke after the other, with SVG masks over the flat picture. With
 * reduced motion the flat logo stays still and only fades.
 *
 * Any click or key ends it from the very first millisecond. It is gone at once
 * when a game starts or when the window is hidden.
 */

import { playLogoFilm, type LogoFilm } from './logo3d'

/** Ends the running film at once; null when none is running. */
let cut: (() => void) | null = null
let played = false

/** The opening: once per start of the launcher. */
export function playSignatureSplash(host: HTMLElement, logoUrl: string, backdropUrl?: string): void {
  if (played) return
  open(host, logoUrl, backdropUrl)
}

/** The same film on demand, as often as asked for. */
export function replaySignatureSplash(host: HTMLElement, logoUrl: string, backdropUrl?: string): void {
  cut?.()
  open(host, logoUrl, backdropUrl)
}

function open(host: HTMLElement, logoUrl: string, backdropUrl?: string): void {
  const root = document.documentElement
  if (root.dataset.gameRunning === 'true') return
  played = true

  const splash = document.createElement('div')
  splash.id = 'teq-splash'
  splash.className = 'teq-splash'
  splash.setAttribute('role', 'presentation')
  splash.innerHTML = '<div class="teq-splash-skip">Click anywhere to skip</div>'

  let film: LogoFilm | null = null
  let timer = 0
  let leaving = false

  /* ---- ways out: listening starts before anything else */

  const onKey = (event: KeyboardEvent): void => {
    if (['Shift', 'Control', 'Alt', 'AltGraph', 'Meta'].includes(event.key)) return
    // The key must not press a button behind the film as well. Shortcuts pass.
    if (!event.ctrlKey && !event.altKey && !event.metaKey) event.preventDefault()
    event.stopImmediatePropagation()
    skip()
  }
  const onHidden = (): void => {
    if (document.hidden) remove()
  }
  const game = new MutationObserver(() => {
    if (root.dataset.gameRunning === 'true') remove()
  })

  function deafen(): void {
    window.removeEventListener('keydown', onKey, true)
    splash.removeEventListener('pointerdown', skip)
  }

  /** Off the page at once, and the graphics card is given everything back. */
  function remove(): void {
    window.clearTimeout(timer)
    leaving = true
    deafen()
    document.removeEventListener('visibilitychange', onHidden)
    game.disconnect()
    splash.remove()
    film?.destroy()
    film = null
    if (cut === remove) cut = null
  }

  /** Fades out: `look` is the class that carries the transition. */
  function leave(look: 'is-skip' | 'is-leaving', after: number): void {
    if (leaving) return
    leaving = true
    deafen()
    film?.freeze()
    window.clearTimeout(timer)
    splash.classList.add(look)
    // The page shows first; giving the graphics memory back may take a moment.
    timer = window.setTimeout(() => {
      splash.remove()
      timer = window.setTimeout(remove, 40)
    }, after)
  }

  function skip(): void {
    leave('is-skip', 150)
  }

  window.addEventListener('keydown', onKey, true)
  splash.addEventListener('pointerdown', skip)
  document.addEventListener('visibilitychange', onHidden)
  game.observe(root, { attributes: true, attributeFilter: ['data-game-running'] })
  cut = remove
  host.appendChild(splash)

  /* ---- what is shown */

  if (window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) {
    splash.dataset.mode = 'still'
    splash.insertAdjacentHTML('afterbegin', `${scenery(backdropUrl)}<img class="teq-splash-still" src="${logoUrl}" alt="Moonshine" draggable="false" />`)
    timer = window.setTimeout(() => leave('is-leaving', 260), 1000)
    return
  }

  const write = (): void => {
    splash.dataset.mode = 'ink'
    splash.insertAdjacentHTML('afterbegin', `${scenery(backdropUrl)}${handwriting(logoUrl)}`)
    timer = window.setTimeout(() => leave('is-leaving', 380), 2050)
  }

  const canvas = document.createElement('canvas')
  canvas.className = 'teq-splash-film'
  canvas.setAttribute('aria-hidden', 'true')
  splash.dataset.mode = 'film'
  splash.prepend(canvas)

  let started = false
  let goal: HTMLElement | null = null
  film = playLogoFilm(canvas, {
    landing: () => goal?.getBoundingClientRect() ?? null,
    onStart() {
      started = true
      splash.classList.add('is-live')
    },
    onLanding() {
      goal = restingLogo(host)
      // The flat logo waits for the solid one instead of showing twice.
      if (goal) splash.dataset.land = goal.classList.contains('brand-logo-img') ? 'brand' : 'hero'
      splash.classList.add('is-landing')
    },
    onEnd() {
      delete splash.dataset.land
      leave('is-leaving', 220)
    },
    onFail() {
      if (started) return skip()
      film?.destroy()
      film = null
      canvas.remove()
      write()
    },
  })
  if (!film) {
    canvas.remove()
    write()
  }
}

/** The logo of the page the film can land on: the large one, else the header's. */
function restingLogo(host: HTMLElement): HTMLElement | null {
  for (const name of ['.teq-hero-logo', '.brand-logo-img']) {
    const logo = host.querySelector<HTMLImageElement>(name)
    if (!logo?.complete || !logo.naturalWidth) continue
    const box = logo.getBoundingClientRect()
    if (box.width > 8 && box.bottom > 0 && box.top < window.innerHeight) return logo
  }
  return null
}

function scenery(backdropUrl?: string): string {
  const picture = backdropUrl ? ` style="background-image:url('${backdropUrl}')"` : ''
  return `<div class="teq-splash-backdrop"${picture}></div><div class="teq-splash-vignette"></div>`
}

/** Strokes in the order a hand writes them; each one uncovers its part of the picture. */
const STROKES: readonly (readonly [name: string, width: number, path: string])[] = [
  ['m', 34, 'M 28 100 Q 53 55 119 29 Q 134 22 120 47 L 14 182 L 185 36 Q 204 18 190 48 L 133 142 Q 139 157 186 112'],
  ['oo', 29, 'M 223 93 Q 201 64 183 116 Q 174 153 208 126 Q 228 109 222 87 Q 233 84 255 86 Q 237 65 224 115 Q 222 143 254 111 L 266 85'],
  ['n', 29, 'M 284 80 L 262 125 Q 333 39 309 96 Q 290 139 335 94'],
  ['s', 27, 'M 357 70 Q 330 79 342 98 Q 349 129 315 113 L 362 91'],
  ['h', 29, 'M 355 112 Q 421 -17 393 43 L 364 107 Q 425 45 399 98 L 428 91'],
  ['i', 26, 'M 435 69 Q 401 128 449 89'],
  ['ne', 28, 'M 455 65 L 438 105 Q 499 38 481 83 Q 480 111 530 61 Q 504 46 499 90 Q 504 112 550 82'],
  ['underline', 25, 'M 548 82 Q 566 116 481 118 Q 186 135 99 186'],
]

function handwriting(logoUrl: string): string {
  const strokes = STROKES.map(([name, width, path]) =>
    `<path class="sig-stroke sig-${name}" d="${path}" stroke-width="${width}" pathLength="100" />`).join('')
  return `
    <div class="teq-splash-stage">
      <div class="teq-splash-glow" aria-hidden="true"></div>
      <svg class="teq-splash-svg" viewBox="0 0 560 200" role="img" aria-label="Moonshine">
        <defs>
          <mask id="teq-sig-mask" maskUnits="userSpaceOnUse" x="0" y="0" width="560" height="200">
            <rect width="560" height="200" fill="black" />
            <g fill="none" stroke="white" stroke-linecap="round" stroke-linejoin="round">${strokes}</g>
            <circle class="sig-i-dot" cx="437" cy="45" r="25" fill="white" />
            <rect class="sig-final-fill" width="560" height="200" fill="white" />
          </mask>
        </defs>
        <image href="${logoUrl}" width="560" height="200" mask="url(#teq-sig-mask)" />
      </svg>
    </div>`
}
