export type CurseForgeModLoader = 1 | 4 | 5 | 6

export type CurseForgeContentType = 'mod' | 'modpack' | 'resourcepack' | 'datapack' | 'shaderpack'

export type CurseForgeSortField = 1 | 2 | 3 | 6 | 11

export type CurseForgeSortOrder = 'asc' | 'desc'

export interface CurseForgeModLinks {
	websiteUrl?: string | null
	wikiUrl?: string | null
	issuesUrl?: string | null
	sourceUrl?: string | null
}

export interface CurseForgeAuthor {
	id: number
	name: string
	url?: string | null
}

export interface CurseForgeModAsset {
	id: number
	modId?: number | null
	title?: string | null
	description?: string | null
	thumbnailUrl?: string | null
	url?: string | null
}

export interface CurseForgeFileIndex {
	gameVersion: string
	fileId: number
	filename?: string
	releaseType?: number
	modLoader?: number | null
}

export interface CurseForgeMod {
	id: number
	gameId: number
	classId: number
	name: string
	slug: string
	summary: string
	downloadCount: number
	isFeatured: boolean
	allowModDistribution?: boolean | null
	isAvailable?: boolean | null
	dateModified?: string | null
	dateReleased?: string | null
	links: CurseForgeModLinks
	authors: CurseForgeAuthor[]
	logo?: CurseForgeModAsset | null
	latestFilesIndexes: CurseForgeFileIndex[]
}

export interface CurseForgeSortableGameVersion {
	gameVersionName: string
	gameVersionPadded?: string | null
	gameVersion?: string | null
	gameVersionReleaseDate?: string | null
	gameVersionTypeId?: number | null
}

export interface CurseForgeFileDependency {
	modId: number
	relationType: number
	fileId?: number | null
}

export interface CurseForgeFileHash {
	value: string
	/** 1 = SHA-1, 2 = MD5 */
	algo: number
}

export interface CurseForgeFile {
	id: number
	modId: number
	isAvailable?: boolean | null
	displayName: string
	fileName: string
	releaseType: number
	fileStatus: number
	fileDate?: string | null
	fileLength: number
	downloadCount: number
	downloadUrl?: string | null
	gameVersions: string[]
	sortableGameVersions: CurseForgeSortableGameVersion[]
	dependencies: CurseForgeFileDependency[]
	hashes: CurseForgeFileHash[]
	alternateFileId?: number | null
	isServerPack?: boolean | null
	fileFingerprint?: number | null
}

export interface CurseForgePagination {
	index: number
	pageSize: number
	resultCount: number
	totalCount: number
}

export interface CurseForgePage<T> {
	data: T[]
	pagination: CurseForgePagination
}

export type CurseForgeSearchResponse = CurseForgePage<CurseForgeMod>
export type CurseForgeFilesResponse = CurseForgePage<CurseForgeFile>

export interface CurseForgeCategory {
	id: number
	classId?: number | null
	name: string
	slug?: string | null
	url?: string | null
	iconUrl?: string | null
	parentCategoryId?: number | null
	displayIndex?: number | null
}

export interface CurseForgeSearchQuery {
	searchFilter?: string
	gameVersion?: string
	modLoaderType?: CurseForgeModLoader
	projectType?: CurseForgeContentType
	categoryIds?: number[]
	sortField?: CurseForgeSortField
	sortOrder?: CurseForgeSortOrder
	index?: number
	pageSize?: number
}

export interface CurseForgeFilesQuery {
	gameVersion?: string
	modLoaderType?: CurseForgeModLoader
	index?: number
	pageSize?: number
}

export interface CurseForgeInstalledFile {
	modId: number
	fileId: number
	modName: string
	fileName: string
	path: string
}

export interface CurseForgeInstallResult {
	installed: CurseForgeInstalledFile[]
}

export interface CurseForgeInstalledModpack {
	instanceId: string
	name: string
	version: string
	gameVersion: string
	loader: string
	loaderVersion?: string | null
	installed: CurseForgeInstalledFile[]
	manualDownloads: CurseForgeManualDownloadRequired[]
	skippedOptional: number
}

export interface CurseForgeManualDownloadRequired {
	modId: number
	fileId: number
	modUrl: string
	fileUrl: string
}

export interface CurseForgeCommandError {
	message: string
	code: string
	data?: CurseForgeManualDownloadRequired
}
