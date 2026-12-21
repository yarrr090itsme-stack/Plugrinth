// Theme Studio: a built-in Plugrinth plugin that changes how the launcher looks.
//
// It turns the chosen style, background and colors into one stylesheet and
// hands it to api.ui.setStyle(). Plugrinth removes that stylesheet when the
// plugin is turned off, so the launcher goes back to normal right away.
//
// Most of Plugrinth's colors are CSS variables (--surface-1 to --surface-5,
// --color-brand, --color-text-primary, ...), so a theme mostly sets those.

const SETTINGS_KEY = 'settings'
const IMAGE_KEY = 'background-image'
/** Plugin storage holds 1 MB, so a background picture is compressed to fit. */
const MAX_IMAGE_CHARS = 650_000
const MAX_IMAGE_SIDE = 1920

const DEFAULT_SETTINGS = Object.freeze({
	style: 'default',
	/** { type: 'style' } uses the style's own background. */
	background: { type: 'style' },
	blur: null,
	dim: null,
	accent: null,
	panel: null,
	panelOpacity: null,
	text: null,
	radius: null,
})

/** Ready-made backgrounds. Pixel textures are drawn when the plugin starts. */
const BACKGROUNDS = {
	aurora: {
		name: 'Aurora',
		css: 'radial-gradient(at 15% 20%, #1fd1a5 0, transparent 45%), radial-gradient(at 85% 10%, #7b5cff 0, transparent 50%), radial-gradient(at 75% 85%, #1f6fff 0, transparent 50%), radial-gradient(at 15% 90%, #c13cff 0, transparent 45%), #0b1020',
	},
	sunset: {
		name: 'Sunset',
		css: 'linear-gradient(160deg, #ffb36b 0%, #ff4f81 45%, #6a2c91 100%)',
	},
	ocean: {
		name: 'Ocean',
		css: 'linear-gradient(160deg, #04122b 0%, #0b4f8a 55%, #19c3d6 100%)',
	},
	forest: {
		name: 'Forest',
		css: 'linear-gradient(160deg, #06150d 0%, #0f4d2c 55%, #3fae5a 100%)',
	},
	synthwave: {
		name: 'Synthwave',
		css: 'radial-gradient(at 50% 115%, #ff2bd6 0, transparent 55%), radial-gradient(at 85% 0%, #2b6bff 0, transparent 45%), linear-gradient(180deg, #0d0221 0%, #261447 60%, #540d6e 100%)',
	},
	pastel: {
		name: 'Pastel',
		css: 'radial-gradient(at 20% 20%, #f7c6ff 0, transparent 50%), radial-gradient(at 80% 30%, #c6e2ff 0, transparent 50%), radial-gradient(at 50% 90%, #ffe0c6 0, transparent 55%), #e9e4f7',
	},
	midnight: {
		name: 'Midnight',
		css: 'radial-gradient(at 30% 20%, #1e2a4a 0, transparent 55%), radial-gradient(at 80% 80%, #2a1e4a 0, transparent 50%), #07080d',
	},
	ember: {
		name: 'Ember',
		css: 'radial-gradient(at 20% 85%, #ff5f1f 0, transparent 50%), radial-gradient(at 85% 15%, #ff1f4b 0, transparent 45%), #12060a',
	},
	stone: {
		name: 'Stone',
		texture: ['#7a7a7a', '#6e6e6e', '#858585', '#626262', '#8f8f8f', '#737373'],
	},
	dirt: {
		name: 'Dirt',
		texture: ['#8b5a2b', '#7a4e25', '#96643a', '#6b4321', '#a0703f', '#5e3b1c'],
	},
	deepslate: {
		name: 'Deepslate',
		texture: ['#3b3b41', '#45454c', '#333338', '#4f4f57', '#2b2b30'],
	},
}

const STYLES = {
	default: {
		name: 'Default',
		description: 'Plugrinth as it is. Your own background and colors still apply.',
		preview: { background: 'midnight', panel: '#1d1f23', accent: '#1bd96a' },
		background: null,
		accent: null,
		panel: null,
		panelOpacity: null,
		text: null,
		radius: null,
		blur: null,
		dim: null,
		css: () => '',
	},
	glass: {
		name: 'Liquid Glass',
		description: 'See-through glass panels with soft highlights.',
		background: { type: 'gradient', id: 'aurora' },
		accent: '#8ec5ff',
		panel: '#121827',
		panelOpacity: 42,
		text: '#f4f7ff',
		radius: 20,
		blur: 0,
		dim: 0,
		css: () => `
.card, .bg-bg-raised, .bg-surface-2, .bg-surface-3, .modal-body {
	background-image: linear-gradient(135deg, rgba(255, 255, 255, 0.11) 0%, rgba(255, 255, 255, 0.03) 38%, rgba(255, 255, 255, 0) 60%, rgba(255, 255, 255, 0.05) 100%) !important;
	box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.22), inset 0 0 0 1px rgba(255, 255, 255, 0.08) !important;
}
[data-button] {
	box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.28), inset 0 0 0 1px rgba(255, 255, 255, 0.12) !important;
}
.app-grid-layout:not(.disable-advanced-rendering) .card,
.app-grid-layout:not(.disable-advanced-rendering) .bg-bg-raised {
	backdrop-filter: blur(16px) saturate(160%);
}
.app-contents::before {
	border-color: rgba(255, 255, 255, 0.16) !important;
	box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.18) !important;
}
`,
	},
	neon: {
		name: 'Neon',
		description: 'Dark panels, glowing buttons and borders.',
		background: { type: 'gradient', id: 'synthwave' },
		accent: '#ff2bd6',
		panel: '#09080f',
		panelOpacity: 82,
		text: '#f3ecff',
		radius: 10,
		blur: 0,
		dim: 15,
		css: ({ accent }) => `
.card, .bg-bg-raised, .modal-body {
	box-shadow: inset 0 0 0 1px ${rgba(accent, 0.38)}, 0 0 18px ${rgba(accent, 0.14)} !important;
}
[data-button][style*="color-brand"], .bg-brand {
	box-shadow: 0 0 14px ${rgba(accent, 0.65)}, 0 0 2px ${accent} !important;
}
h1, h2, .text-brand {
	text-shadow: 0 0 10px ${rgba(accent, 0.7)}, 0 0 26px ${rgba(accent, 0.3)};
}
::selection {
	background: ${rgba(accent, 0.4)};
}
`,
	},
	soft: {
		name: 'Soft',
		description: 'Calm pastel colors, round corners, no hard borders.',
		background: { type: 'gradient', id: 'pastel' },
		accent: '#c9b2ff',
		panel: '#24222e',
		panelOpacity: 90,
		text: '#eeeaf6',
		radius: 24,
		blur: 0,
		dim: 55,
		css: () => `
.card, .bg-bg-raised, .modal-body {
	box-shadow: 0 12px 32px rgba(0, 0, 0, 0.22) !important;
}
[class*="border-surface"], [class*="border-button"] {
	border-color: rgba(255, 255, 255, 0.05) !important;
}
.app-contents::before {
	border-color: transparent !important;
}
`,
	},
	pixel: {
		name: 'Pixel',
		description: 'Square, blocky panels and buttons, like the Minecraft menus.',
		background: { type: 'gradient', id: 'deepslate' },
		accent: '#5fbf3a',
		panel: '#2b2b2b',
		panelOpacity: 86,
		text: '#ffffff',
		radius: 0,
		blur: 0,
		dim: 20,
		css: ({ radius }) => `
${radius === 0 ? '*, *::before, *::after { border-radius: 0 !important; }' : ''}
h1, h2, h3, [data-button], .font-extrabold {
	font-family: Consolas, 'Lucida Console', 'Courier New', monospace !important;
	letter-spacing: 0.02em;
}
[data-button] {
	box-shadow: inset 2px 2px 0 rgba(255, 255, 255, 0.28), inset -2px -2px 0 rgba(0, 0, 0, 0.4), 0 0 0 2px #000 !important;
}
.card, .bg-bg-raised, .modal-body {
	box-shadow: inset 0 0 0 2px rgba(0, 0, 0, 0.6), inset 3px 3px 0 rgba(255, 255, 255, 0.08), inset -3px -3px 0 rgba(0, 0, 0, 0.3) !important;
}
img {
	image-rendering: pixelated;
}
`,
	},
}

/** Tailwind's rounded-* sizes in px, so the corner slider can scale them too. */
const TAILWIND_RADII = {
	'rounded-sm': 2,
	rounded: 4,
	'rounded-md': 6,
	'rounded-lg': 8,
	'rounded-xl': 12,
	'rounded-2xl': 16,
	'rounded-3xl': 24,
}

export default async function activate(api) {
	const textures = {}
	for (const [id, background] of Object.entries(BACKGROUNDS)) {
		if (background.texture) textures[id] = drawTexture(background.texture, id.length * 7919)
	}

	let settings = normalizeSettings(await api.storage.get(SETTINGS_KEY))
	let image = await api.storage.get(IMAGE_KEY)
	let saveTimer = null

	function apply() {
		api.ui.setStyle(buildCss(settings, image, textures))
	}

	function update(patch, { save = true } = {}) {
		settings = { ...settings, ...patch }
		apply()
		if (save) {
			clearTimeout(saveTimer)
			saveTimer = setTimeout(() => api.storage.set(SETTINGS_KEY, settings), 300)
		}
	}

	async function setImage(dataUrl) {
		await api.storage.set(IMAGE_KEY, dataUrl)
		image = dataUrl
	}

	// The default panel color follows the app's light/dark theme, so rebuild
	// the stylesheet when the theme changes.
	const themeObserver = new MutationObserver(apply)
	themeObserver.observe(document.documentElement, { attributes: true, attributeFilter: ['class'] })
	apply()

	api.ui.addPage('studio', 'Theme Studio', (container) => {
		renderStudio(container, {
			get settings() {
				return settings
			},
			get image() {
				return image
			},
			textures,
			update,
			setImage,
		})
	})
	api.ui.addSidebarButton('Themes', 'paintbrush', () => api.ui.openPage('studio'))

	return () => {
		themeObserver.disconnect()
		clearTimeout(saveTimer)
	}
}

function normalizeSettings(saved) {
	const settings = { ...DEFAULT_SETTINGS, ...(saved && typeof saved === 'object' ? saved : {}) }
	if (!Object.hasOwn(STYLES, settings.style)) settings.style = 'default'
	return settings
}

/** Turns the settings into the stylesheet for api.ui.setStyle(). */
function buildCss(settings, image, textures) {
	const style = STYLES[settings.style]
	const pick = (key) => settings[key] ?? style[key] ?? null

	const background = resolveBackground(settings, style, image, textures)
	const accent = pick('accent')
	let panel = pick('panel')
	let opacity = pick('panelOpacity')
	const changesPanels = panel !== null || opacity !== null || background !== null
	if (changesPanels) {
		panel ??= themePanelColor()
		opacity ??= background ? 80 : 100
	}
	const text = pick('text') ?? (panel && luminance(panel) > 0.55 ? '#1b1b1f' : null)
	const radius = pick('radius')

	const vars = []
	if (accent) {
		vars.push(
			`--color-brand: ${accent}`,
			`--color-brand-highlight: ${rgba(accent, 0.22)}`,
			`--color-brand-shadow: ${rgba(accent, 0.6)}`,
			`--color-accent-contrast: ${luminance(accent) > 0.5 ? '#000000' : '#ffffff'}`,
			`--color-focus-ring: ${accent}`,
			`--loading-bar-gradient: linear-gradient(to right, ${accent} 0%, ${mix(accent, '#ffffff', 0.35)} 100%)`,
		)
	}
	if (changesPanels) {
		const alpha = opacity / 100
		for (const [name, color] of Object.entries(surfaceColors(panel))) {
			const strong = name === '4' || name === '5'
			vars.push(`--surface-${name}: ${rgba(color, strong ? Math.min(1, alpha + 0.2) : alpha)}`)
		}
	}
	if (text) {
		vars.push(
			`--color-text-primary: ${text}`,
			`--color-text-default: ${rgba(text, 0.82)}`,
			`--color-text-tertiary: ${rgba(text, 0.62)}`,
		)
	}
	if (radius !== null) {
		vars.push(
			`--radius-xs: ${radius * 0.25}px`,
			`--radius-sm: ${radius * 0.5}px`,
			`--radius-md: ${radius * 0.75}px`,
			`--radius-lg: ${radius}px`,
			`--radius-xl: ${radius * 1.25}px`,
		)
	}

	let css = ''
	if (vars.length > 0) css += `:root:root {\n${vars.map((v) => `\t${v} !important;`).join('\n')}\n}\n`
	if (background) css += backgroundCss(background, pick('blur') ?? 0, pick('dim') ?? 0)
	if (changesPanels) css += floatingPanelsCss(panel, opacity)
	if (radius !== null) {
		for (const [name, px] of Object.entries(TAILWIND_RADII)) {
			css += `.${name} { border-radius: ${(px / 16) * radius}px !important; }\n`
		}
	}
	css += style.css({ accent: accent ?? '#1bd96a', panel, text, radius })
	return css
}

function resolveBackground(settings, style, image, textures) {
	const choice = settings.background?.type === 'style' ? style.background : settings.background
	if (!choice || choice.type === 'none') return null
	if (choice.type === 'image') {
		return image ? { layer: `url("${image}")`, size: 'cover', pixelated: false } : null
	}
	const preset = BACKGROUNDS[choice.id]
	if (!preset) return null
	if (preset.texture) {
		return { layer: `url("${textures[choice.id]}")`, size: '128px 128px', pixelated: true }
	}
	return { layer: preset.css, size: 'cover', pixelated: false }
}

function backgroundCss(background, blur, dim) {
	return `
body::before {
	content: '';
	position: fixed;
	inset: ${-blur * 2}px;
	z-index: -1;
	pointer-events: none;
	background: ${background.layer};
	background-size: ${background.size};
	background-position: center;
	${background.pixelated ? 'image-rendering: pixelated;' : ''}
	filter: blur(${blur}px) brightness(${(100 - dim) / 100});
}
.app-grid-layout {
	background-color: transparent !important;
}
`
}

/** Menus and dialogs float over other content, so they stay almost solid. */
function floatingPanelsCss(panel, opacity) {
	const solid = rgba(surfaceColors(panel)['3'], Math.max(opacity / 100, 0.94))
	return `
.modal-body, [role="menu"], [role="listbox"], [role="tooltip"], .v-popper__inner {
	background-color: ${solid} !important;
}
`
}

/** The panel color of the app's own theme, used when only the opacity changes. */
function themePanelColor() {
	const classes = document.documentElement.classList
	if (classes.contains('light-mode')) return '#f5f5f5'
	if (classes.contains('oled-mode')) return '#09090a'
	return '#1d1f23'
}

/** Plugrinth's five surface levels, made from one panel color. */
function surfaceColors(panel) {
	if (luminance(panel) < 0.45) {
		return {
			1: mix(panel, '#000000', 0.12),
			'1-5': mix(panel, '#000000', 0.06),
			2: panel,
			'2-5': mix(panel, '#ffffff', 0.03),
			3: mix(panel, '#ffffff', 0.06),
			4: mix(panel, '#ffffff', 0.13),
			5: mix(panel, '#ffffff', 0.2),
		}
	}
	return {
		1: mix(panel, '#000000', 0.06),
		'1-5': mix(panel, '#000000', 0.03),
		2: panel,
		'2-5': mix(panel, '#ffffff', 0.25),
		3: mix(panel, '#ffffff', 0.5),
		4: mix(panel, '#000000', 0.1),
		5: mix(panel, '#000000', 0.18),
	}
}

/** Draws a 16x16 pixel texture from a palette. The same seed gives the same picture. */
function drawTexture(palette, seed) {
	const canvas = document.createElement('canvas')
	canvas.width = 16
	canvas.height = 16
	const context = canvas.getContext('2d')
	let state = seed
	const random = () => {
		state = (state * 1103515245 + 12345) % 2147483648
		return state / 2147483648
	}
	for (let y = 0; y < 16; y++) {
		for (let x = 0; x < 16; x++) {
			context.fillStyle = palette[Math.floor(random() * palette.length)]
			context.fillRect(x, y, 1, 1)
		}
	}
	return canvas.toDataURL('image/png')
}

/** Shrinks and compresses a picture until it fits in the plugin's storage. */
async function compressPicture(file) {
	const bitmap = await createImageBitmap(file)
	let scale = Math.min(1, MAX_IMAGE_SIDE / Math.max(bitmap.width, bitmap.height))
	for (let attempt = 0; attempt < 6; attempt++) {
		const canvas = document.createElement('canvas')
		canvas.width = Math.max(1, Math.round(bitmap.width * scale))
		canvas.height = Math.max(1, Math.round(bitmap.height * scale))
		canvas.getContext('2d').drawImage(bitmap, 0, 0, canvas.width, canvas.height)
		for (const quality of [0.86, 0.74, 0.62]) {
			const dataUrl = canvas.toDataURL('image/jpeg', quality)
			if (dataUrl.length <= MAX_IMAGE_CHARS) return dataUrl
		}
		scale *= 0.75
	}
	throw new Error('This picture is too large. Try a smaller one.')
}

function parseHex(hex) {
	const value = parseInt(hex.slice(1), 16)
	return { r: (value >> 16) & 255, g: (value >> 8) & 255, b: value & 255 }
}

function toHex({ r, g, b }) {
	return `#${[r, g, b].map((c) => Math.round(c).toString(16).padStart(2, '0')).join('')}`
}

/** Mixes `amount` (0-1) of color `b` into color `a`. */
function mix(a, b, amount) {
	const x = parseHex(a)
	const y = parseHex(b)
	return toHex({
		r: x.r + (y.r - x.r) * amount,
		g: x.g + (y.g - x.g) * amount,
		b: x.b + (y.b - x.b) * amount,
	})
}

function rgba(hex, alpha) {
	const { r, g, b } = parseHex(hex)
	return `rgba(${r}, ${g}, ${b}, ${Math.round(alpha * 1000) / 1000})`
}

function luminance(hex) {
	const { r, g, b } = parseHex(hex)
	return (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255
}

function el(tag, props = {}, ...children) {
	const element = document.createElement(tag)
	for (const [key, value] of Object.entries(props)) {
		if (key === 'class') element.className = value
		else if (key === 'style') element.style.cssText = value
		else if (key.startsWith('on')) element.addEventListener(key.slice(2), value)
		else if (value !== false && value !== null && value !== undefined) {
			element.setAttribute(key, value === true ? '' : String(value))
		}
	}
	element.append(...children.filter((child) => child !== null && child !== false))
	return element
}

const STUDIO_CSS = `
.ts-root { display: flex; flex-direction: column; gap: 1.5rem; max-width: 60rem; }
.ts-section { display: flex; flex-direction: column; gap: 0.75rem; }
.ts-section-head { display: flex; align-items: center; justify-content: space-between; gap: 1rem; }
.ts-section h2 { margin: 0; font-size: 1.1rem; color: var(--color-contrast); }
.ts-hint { margin: 0; color: var(--color-secondary); font-size: 0.875rem; }
.ts-grid { display: grid; gap: 0.75rem; grid-template-columns: repeat(auto-fill, minmax(10.5rem, 1fr)); }
.ts-card { display: flex; flex-direction: column; gap: 0.5rem; padding: 0.5rem; border: 2px solid transparent; border-radius: var(--radius-lg); background: var(--color-raised-bg); color: var(--color-base); cursor: pointer; text-align: left; font: inherit; }
.ts-card:hover { filter: brightness(1.1); }
.ts-card.ts-selected { border-color: var(--color-brand); }
.ts-card-title { font-weight: 700; color: var(--color-contrast); }
.ts-card-text { font-size: 0.8rem; color: var(--color-secondary); line-height: 1.25; }
.ts-preview { position: relative; height: 4.5rem; border-radius: calc(var(--radius-lg) - 0.25rem); overflow: hidden; background-size: cover; background-position: center; }
.ts-preview-panel { position: absolute; left: 12%; top: 18%; right: 12%; bottom: 18%; display: flex; align-items: center; gap: 0.4rem; padding: 0 0.6rem; }
.ts-preview-line { height: 0.4rem; flex: 1; border-radius: 1rem; background: currentColor; opacity: 0.5; }
.ts-preview-dot { width: 1.4rem; height: 0.8rem; border-radius: 1rem; }
.ts-swatches { display: grid; gap: 0.5rem; grid-template-columns: repeat(auto-fill, minmax(6.5rem, 1fr)); }
.ts-swatch { display: flex; flex-direction: column; gap: 0.35rem; padding: 0.35rem; border: 2px solid transparent; border-radius: var(--radius-md); background: var(--color-raised-bg); color: var(--color-base); cursor: pointer; font: inherit; font-size: 0.8rem; text-align: center; }
.ts-swatch.ts-selected { border-color: var(--color-brand); }
.ts-swatch-image { height: 3rem; border-radius: calc(var(--radius-md) - 0.2rem); background-size: cover; background-position: center; display: flex; align-items: center; justify-content: center; color: var(--color-secondary); font-size: 0.75rem; }
.ts-rows { display: flex; flex-direction: column; gap: 0.5rem; padding: 1rem; border-radius: var(--radius-lg); background: var(--color-raised-bg); }
.ts-row { display: grid; grid-template-columns: 11rem 1fr auto; align-items: center; gap: 1rem; min-height: 2.25rem; }
.ts-row-label { color: var(--color-contrast); font-weight: 600; }
.ts-row-control { display: flex; align-items: center; gap: 0.75rem; }
.ts-row-control input[type="range"] { flex: 1; accent-color: var(--color-brand); }
.ts-row-control input[type="color"] { width: 3rem; height: 2rem; padding: 0; border: none; border-radius: var(--radius-sm); background: none; cursor: pointer; }
.ts-value { min-width: 3.5rem; color: var(--color-secondary); font-variant-numeric: tabular-nums; }
.ts-button { padding: 0.45rem 0.9rem; border: none; border-radius: var(--radius-md); background: var(--color-button-bg); color: var(--color-base); font: inherit; font-weight: 600; cursor: pointer; }
.ts-button:hover { filter: brightness(1.15); }
.ts-button.ts-primary { background: var(--color-brand); color: var(--color-accent-contrast); }
.ts-link { border: none; background: none; color: var(--color-secondary); font: inherit; font-size: 0.8rem; cursor: pointer; text-decoration: underline; }
.ts-link[disabled] { visibility: hidden; }
.ts-error { margin: 0; color: var(--color-red); font-size: 0.875rem; }
`

/** Draws the Theme Studio page. It redraws itself after every choice. */
function renderStudio(container, studio) {
	let error = ''

	function redraw() {
		container.replaceChildren(el('style', {}, STUDIO_CSS), page())
	}

	function choose(patch) {
		error = ''
		studio.update(patch)
		redraw()
	}

	function page() {
		const { settings } = studio
		const style = STYLES[settings.style]
		return el(
			'div',
			{ class: 'ts-root' },
			el(
				'div',
				{ class: 'ts-section-head' },
				el(
					'p',
					{ class: 'ts-hint' },
					'Pick a style, then make it yours. Changes show up right away and are saved automatically.',
				),
				el(
					'button',
					{
						class: 'ts-button',
						onclick: () => choose({ ...DEFAULT_SETTINGS }),
					},
					'Reset everything',
				),
			),
			stylesSection(settings),
			backgroundSection(settings, style),
			colorsSection(settings, style),
		)
	}

	function stylesSection(settings) {
		const cards = Object.entries(STYLES).map(([id, style]) => {
			const preview = style.preview ?? {
				background: style.background?.id,
				panel: style.panel,
				accent: style.accent,
			}
			return el(
				'button',
				{
					class: `ts-card ${settings.style === id ? 'ts-selected' : ''}`,
					onclick: () => choose({ style: id }),
				},
				previewBox(preview, style.panelOpacity ?? 100, style.radius ?? 12, style.text),
				el('span', { class: 'ts-card-title' }, style.name),
				el('span', { class: 'ts-card-text' }, style.description),
			)
		})
		return el(
			'section',
			{ class: 'ts-section' },
			el('h2', {}, 'Style'),
			el('div', { class: 'ts-grid' }, ...cards),
		)
	}

	function previewBox(preview, opacity, radius, text) {
		const box = el('div', { class: 'ts-preview' })
		box.style.background = backgroundPreview(preview.background)
		box.style.backgroundSize = BACKGROUNDS[preview.background]?.texture ? '48px 48px' : 'cover'
		box.style.imageRendering = BACKGROUNDS[preview.background]?.texture ? 'pixelated' : ''
		const panel = el('div', { class: 'ts-preview-panel' })
		panel.style.background = rgba(preview.panel, opacity / 100)
		panel.style.borderRadius = `${Math.min(radius, 16) * 0.6}px`
		panel.style.color = text ?? '#ffffff'
		const dot = el('span', { class: 'ts-preview-dot' })
		dot.style.background = preview.accent
		dot.style.borderRadius = `${Math.min(radius, 16)}px`
		panel.append(el('span', { class: 'ts-preview-line' }), dot)
		box.append(panel)
		return box
	}

	function backgroundPreview(id) {
		const preset = BACKGROUNDS[id]
		if (!preset) return '#16181c'
		return preset.texture ? `url("${studio.textures[id]}")` : preset.css
	}

	function backgroundSection(settings, style) {
		const current = settings.background ?? { type: 'style' }
		const isSelected = (choice) =>
			current.type === choice.type && (choice.type !== 'gradient' || current.id === choice.id)

		const swatch = (choice, label, look) => {
			const image = el('div', { class: 'ts-swatch-image' })
			if (look.background) {
				image.style.background = look.background
				image.style.backgroundSize = look.size ?? 'cover'
				image.style.backgroundPosition = 'center'
				if (look.pixelated) image.style.imageRendering = 'pixelated'
			} else {
				image.textContent = look.text ?? ''
				image.style.background = 'var(--color-button-bg)'
			}
			return el(
				'button',
				{
					class: `ts-swatch ${isSelected(choice) ? 'ts-selected' : ''}`,
					onclick: () => choose({ background: choice }),
				},
				image,
				el('span', {}, label),
			)
		}

		const styleDefault = style.background
			? swatch({ type: 'style' }, `Style default`, {
					background: backgroundPreview(style.background.id),
					size: BACKGROUNDS[style.background.id]?.texture ? '48px 48px' : 'cover',
					pixelated: Boolean(BACKGROUNDS[style.background.id]?.texture),
				})
			: swatch({ type: 'style' }, 'Style default', { text: 'None' })

		const swatches = [
			styleDefault,
			swatch({ type: 'none' }, 'No background', { text: 'Off' }),
			...Object.entries(BACKGROUNDS).map(([id, preset]) =>
				swatch({ type: 'gradient', id }, preset.name, {
					background: backgroundPreview(id),
					size: preset.texture ? '48px 48px' : 'cover',
					pixelated: Boolean(preset.texture),
				}),
			),
		]
		if (studio.image) {
			swatches.push(
				swatch({ type: 'image' }, 'My picture', {
					background: `url("${studio.image}")`,
				}),
			)
		}

		const fileInput = el('input', {
			type: 'file',
			accept: 'image/png, image/jpeg, image/webp, image/gif, image/bmp',
			style: 'display: none',
			onchange: async (event) => {
				const file = event.target.files?.[0]
				if (!file) return
				try {
					const dataUrl = await compressPicture(file)
					await studio.setImage(dataUrl)
					choose({ background: { type: 'image' } })
				} catch (e) {
					error = e instanceof Error ? e.message : String(e)
					redraw()
				}
			},
		})

		return el(
			'section',
			{ class: 'ts-section' },
			el(
				'div',
				{ class: 'ts-section-head' },
				el('h2', {}, 'Background'),
				el(
					'div',
					{ class: 'ts-row-control' },
					studio.image
						? el(
								'button',
								{
									class: 'ts-button',
									onclick: async () => {
										await studio.setImage(null)
										choose({
											background:
												current.type === 'image' ? { type: 'style' } : current,
										})
									},
								},
								'Remove my picture',
							)
						: null,
					el(
						'button',
						{ class: 'ts-button ts-primary', onclick: () => fileInput.click() },
						studio.image ? 'Change my picture' : 'Choose a picture…',
					),
					fileInput,
				),
			),
			error ? el('p', { class: 'ts-error' }, error) : null,
			el('div', { class: 'ts-swatches' }, ...swatches),
			el(
				'div',
				{ class: 'ts-rows' },
				sliderRow('Blur', 'blur', style, 0, 40, (v) => `${v} px`),
				sliderRow('Darken', 'dim', style, 0, 85, (v) => `${v}%`),
			),
		)
	}

	function colorsSection(settings, style) {
		return el(
			'section',
			{ class: 'ts-section' },
			el('h2', {}, 'Colors and shape'),
			el(
				'p',
				{ class: 'ts-hint' },
				'"Style default" puts a setting back to what the chosen style uses.',
			),
			el(
				'div',
				{ class: 'ts-rows' },
				colorRow('Accent color', 'accent', style, '#1bd96a'),
				colorRow('Panel color', 'panel', style, themePanelColor()),
				sliderRow('Panel opacity', 'panelOpacity', style, 15, 100, (v) => `${v}%`),
				colorRow('Text color', 'text', style, '#ffffff'),
				sliderRow('Corner rounding', 'radius', style, 0, 32, (v) => `${v} px`),
			),
		)
	}

	function resetLink(key) {
		return el(
			'button',
			{
				class: 'ts-link',
				disabled: studio.settings[key] === null,
				onclick: () => choose({ [key]: null }),
			},
			'Style default',
		)
	}

	function colorRow(label, key, style, fallback) {
		const value = studio.settings[key] ?? style[key] ?? fallback
		const input = el('input', {
			type: 'color',
			value,
			oninput: (event) => studio.update({ [key]: event.target.value }),
			onchange: () => redraw(),
		})
		return el(
			'div',
			{ class: 'ts-row' },
			el('span', { class: 'ts-row-label' }, label),
			el('div', { class: 'ts-row-control' }, input),
			resetLink(key),
		)
	}

	function sliderRow(label, key, style, min, max, format) {
		const defaults = { blur: 0, dim: 0, panelOpacity: 100, radius: 16 }
		const value = studio.settings[key] ?? style[key] ?? defaults[key]
		const output = el('span', { class: 'ts-value' }, format(value))
		const input = el('input', {
			type: 'range',
			min,
			max,
			value,
			oninput: (event) => {
				const next = Number(event.target.value)
				output.textContent = format(next)
				studio.update({ [key]: next })
			},
			onchange: () => redraw(),
		})
		return el(
			'div',
			{ class: 'ts-row' },
			el('span', { class: 'ts-row-label' }, label),
			el('div', { class: 'ts-row-control' }, input, output),
			resetLink(key),
		)
	}

	redraw()
}
