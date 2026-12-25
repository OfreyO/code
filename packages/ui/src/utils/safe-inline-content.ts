import DOMPurify from 'dompurify'
import type { ObjectDirective } from 'vue'

function render(el: HTMLElement, html: string, links: boolean) {
	const fragment = DOMPurify.sanitize(html, {
		RETURN_DOM_FRAGMENT: true,
		ALLOWED_TAGS: links
			? ['a', 'b', 'strong', 'em', 'br', 'code']
			: ['span', 'br', 'b', 'i', 'strong', 'em', 'u', 's'],
		ALLOWED_ATTR: links ? ['href'] : ['style'],
		ALLOWED_URI_REGEXP: /^https:\/\//i,
		ALLOW_DATA_ATTR: false,
		ALLOW_ARIA_ATTR: false,
	})
	for (const span of fragment.querySelectorAll<HTMLElement>('[style]')) {
		const { color, fontWeight, fontStyle, textDecorationLine } = span.style
		span.removeAttribute('style')
		if (!color.includes('var(')) span.style.color = color
		span.style.fontWeight = fontWeight
		span.style.fontStyle = fontStyle
		span.style.textDecorationLine = textDecorationLine
	}
	el.replaceChildren(fragment)
}

export const vSafeInline: ObjectDirective<HTMLElement, string> = {
	mounted(el, { value, arg }) {
		render(el, value, arg === 'links')
	},
	updated(el, { value, oldValue, arg }) {
		if (value !== oldValue) render(el, value, arg === 'links')
	},
}
