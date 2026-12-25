import { createContext } from '@modrinth/ui'

export interface AppSettingsModalContext {
	close: () => boolean
	showCurseForgeSettings: () => void
}

export const [injectAppSettingsModal, provideAppSettingsModal] =
	createContext<AppSettingsModalContext>('AppSettingsModal', 'appSettingsModal')
