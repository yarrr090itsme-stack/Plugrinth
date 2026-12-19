// Hello Plugin: an example Plugrinth plugin.
//
// Plugrinth calls the default export once, when the plugin is turned on,
// and passes it the plugin API.

export default function activate(api) {
	// 1. A page of our own. Plugrinth calls render() each time the page opens
	//    and gives it an empty element to draw into.
	api.ui.addPage('hello', 'Hello from a plugin', (container) => {
		const intro = document.createElement('p')
		intro.textContent = `This page is drawn by "${api.plugin.name}" v${api.plugin.version}.`
		container.append(intro)

		// Count how many times the page was opened, using the plugin's own storage.
		const visits = document.createElement('p')
		container.append(visits)
		api.storage.get('visits').then(async (count) => {
			const next = (count ?? 0) + 1
			await api.storage.set('visits', next)
			visits.textContent = `You opened this page ${next} time(s).`
		})

		// List the instances (read only).
		const heading = document.createElement('h2')
		heading.textContent = 'Your instances'
		const list = document.createElement('ul')
		container.append(heading, list)
		api.instances.list().then((instances) => {
			if (instances.length === 0) {
				list.textContent = 'No instances yet.'
			}
			for (const instance of instances) {
				const item = document.createElement('li')
				item.textContent = `${instance.name} (Minecraft ${instance.gameVersion}, ${instance.loader})`
				list.append(item)
			}
		})

		const button = document.createElement('button')
		button.textContent = 'Say hello'
		// The app's theme colors are CSS variables, so the button matches light and dark themes.
		button.style.cssText = `
			margin-top: 1rem;
			padding: 0.5rem 1rem;
			border: none;
			border-radius: var(--radius-md);
			background: var(--color-brand);
			color: var(--color-accent-contrast);
			font-weight: 600;
			cursor: pointer;
		`
		button.addEventListener('click', () => api.ui.notify('Hello from Hello Plugin!'))
		container.append(button)
	})

	// 2. A button in the left sidebar that opens the page.
	api.ui.addSidebarButton('Hello Plugin', 'sparkles', () => {
		api.ui.openPage('hello')
	})

	// 3. A notification when a game starts.
	api.events.on('instance:launch', (event) => {
		api.ui.notify(`Have fun in ${event.instanceName ?? 'Minecraft'}!`)
	})
}

// Optional: called when the plugin is turned off or reloaded.
export function deactivate() {}
