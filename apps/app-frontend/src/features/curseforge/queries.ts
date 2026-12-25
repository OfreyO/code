import { queryOptions } from '@tanstack/vue-query'

import {
	getCurseForgeCategories,
	getCurseForgeMod,
	getCurseForgeModFiles,
	hasCurseForgeApiKey,
	searchCurseForgeMods,
} from '@/platform/app-lib/curseforge/commands'
import type {
	CurseForgeContentType,
	CurseForgeFilesQuery,
	CurseForgeSearchQuery,
} from '@/platform/app-lib/curseforge/types'

const SEARCH_STALE_TIME = 1000 * 60

export const curseForgeKeys = {
	all: ['curseforge'] as const,
	apiKey: () => [...curseForgeKeys.all, 'api-key'] as const,
	search: (query: CurseForgeSearchQuery) => [...curseForgeKeys.all, 'search', query] as const,
	mod: (modId: number | null) => [...curseForgeKeys.all, 'mod', modId] as const,
	files: (modId: number | null, query: CurseForgeFilesQuery) =>
		[...curseForgeKeys.mod(modId), 'files', query] as const,
	categories: (projectType: CurseForgeContentType) =>
		[...curseForgeKeys.all, 'categories', projectType] as const,
}

export function curseForgeApiKeyQueryOptions() {
	return queryOptions({
		queryKey: curseForgeKeys.apiKey(),
		queryFn: hasCurseForgeApiKey,
		networkMode: 'always',
		staleTime: 0,
	})
}

export function curseForgeSearchQueryOptions(query: CurseForgeSearchQuery) {
	return queryOptions({
		queryKey: curseForgeKeys.search(query),
		queryFn: () => searchCurseForgeMods(query),
		staleTime: SEARCH_STALE_TIME,
		retry: false,
	})
}

export function curseForgeModQueryOptions(modId: number | null) {
	return queryOptions({
		queryKey: curseForgeKeys.mod(modId),
		queryFn: () => getCurseForgeMod(modId as number),
		enabled: modId !== null,
		staleTime: SEARCH_STALE_TIME,
		retry: false,
	})
}

export function curseForgeModFilesQueryOptions(modId: number | null, query: CurseForgeFilesQuery) {
	return queryOptions({
		queryKey: curseForgeKeys.files(modId, query),
		queryFn: () => getCurseForgeModFiles(modId as number, query),
		enabled: modId !== null,
		staleTime: SEARCH_STALE_TIME,
		retry: false,
	})
}

export function curseForgeCategoriesQueryOptions(projectType: CurseForgeContentType) {
	return queryOptions({
		queryKey: curseForgeKeys.categories(projectType),
		queryFn: () => getCurseForgeCategories(projectType),
		staleTime: SEARCH_STALE_TIME,
		retry: false,
	})
}
