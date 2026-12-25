import { invoke } from '@tauri-apps/api/core'

import type {
	CurseForgeCategory,
	CurseForgeCommandError,
	CurseForgeContentType,
	CurseForgeFile,
	CurseForgeFilesQuery,
	CurseForgeFilesResponse,
	CurseForgeInstalledModpack,
	CurseForgeInstallResult,
	CurseForgeManualDownloadRequired,
	CurseForgeMod,
	CurseForgeSearchQuery,
	CurseForgeSearchResponse,
} from './types'

export function hasCurseForgeApiKey(): Promise<boolean> {
	return invoke<boolean>('plugin:curseforge|curseforge_has_api_key')
}

export function setCurseForgeApiKey(apiKey: string | null): Promise<void> {
	return invoke('plugin:curseforge|curseforge_set_api_key', { apiKey })
}

export function searchCurseForgeMods(
	query: CurseForgeSearchQuery,
): Promise<CurseForgeSearchResponse> {
	return invoke<CurseForgeSearchResponse>('plugin:curseforge|curseforge_search_mods', { query })
}

export function getCurseForgeMod(modId: number): Promise<CurseForgeMod> {
	return invoke<CurseForgeMod>('plugin:curseforge|curseforge_get_mod', { modId })
}

export function getCurseForgeCategories(
	projectType: CurseForgeContentType,
): Promise<CurseForgeCategory[]> {
	return invoke<CurseForgeCategory[]>('plugin:curseforge|curseforge_get_categories', {
		projectType,
	})
}

export function getCurseForgeModFiles(
	modId: number,
	query: CurseForgeFilesQuery,
): Promise<CurseForgeFilesResponse> {
	return invoke<CurseForgeFilesResponse>('plugin:curseforge|curseforge_get_mod_files', {
		modId,
		query,
	})
}

export function getCurseForgeModFile(modId: number, fileId: number): Promise<CurseForgeFile> {
	return invoke<CurseForgeFile>('plugin:curseforge|curseforge_get_mod_file', { modId, fileId })
}

export function installCurseForgeMod(
	instanceId: string,
	modId: number,
	fileId?: number,
): Promise<CurseForgeInstallResult> {
	return invoke<CurseForgeInstallResult>('plugin:curseforge|curseforge_install_mod', {
		instanceId,
		modId,
		fileId: fileId ?? null,
	})
}

export function installCurseForgeModpack(
	modId: number,
	fileId: number,
): Promise<CurseForgeInstalledModpack> {
	return invoke<CurseForgeInstalledModpack>('plugin:curseforge|curseforge_install_modpack', {
		modId,
		fileId,
	})
}

function asCurseForgeCommandError(error: unknown): CurseForgeCommandError | null {
	if (typeof error === 'string') {
		try {
			const parsed = JSON.parse(error) as unknown
			return asCurseForgeCommandError(parsed)
		} catch {
			return null
		}
	}
	if (typeof error !== 'object' || error === null || !('code' in error)) {
		return null
	}
	const code = error.code
	const message = 'message' in error && typeof error.message === 'string' ? error.message : ''
	if (typeof code !== 'string') return null
	return {
		code,
		message,
		data: 'data' in error ? (error.data as CurseForgeCommandError['data']) : undefined,
	}
}

export function getCurseForgeErrorCode(error: unknown): string | null {
	return asCurseForgeCommandError(error)?.code ?? null
}

export function getCurseForgeErrorMessage(error: unknown): string {
	const commandError = asCurseForgeCommandError(error)
	if (commandError?.message) return commandError.message
	if (error instanceof Error) return error.message
	if (typeof error === 'string') return error
	return 'CurseForge request failed.'
}

export function getManualDownloadRequired(error: unknown): CurseForgeManualDownloadRequired | null {
	const commandError = asCurseForgeCommandError(error)
	if (commandError?.code !== 'curseforge_manual_download_required') return null
	return commandError.data ?? null
}
