<script setup lang="ts">
import {
	BoxIcon,
	CheckIcon,
	DownloadIcon,
	ExternalIcon,
	PlusIcon,
	SpinnerIcon,
} from '@modrinth/assets'
import {
	Admonition,
	BrowsePageLayout,
	BrowseSidebar,
	Button,
	Combobox,
	commonMessages,
	defineMessages,
	type FilterOption,
	type FilterType,
	type FilterValue,
	formatCategoryHeader,
	injectBrowseManager,
	injectNotificationManager,
	NewModal,
	Pagination,
	ProjectCard,
	ProjectCardList,
	type ProjectType,
	provideBrowseManager,
	type SortType,
	useVIntl,
} from '@modrinth/ui'
import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'

import {
	curseForgeCategoriesQueryOptions,
	curseForgeModFilesQueryOptions,
	curseForgeModQueryOptions,
	curseForgeSearchQueryOptions,
} from '@/features/curseforge/queries'
import { injectAppSettingsModal } from '@/features/settings/app-settings-modal/context'
import type { GameInstance } from '@/helpers/types'
import {
	instanceContentQueryOptions,
	instanceKeys,
	instanceListQueryOptions,
} from '@/pages/instance/query-options'
import {
	getCurseForgeErrorCode,
	getCurseForgeErrorMessage,
	getCurseForgeModFiles,
	getManualDownloadRequired,
	installCurseForgeMod,
	installCurseForgeModpack,
} from '@/platform/app-lib/curseforge/commands'
import type {
	CurseForgeContentType,
	CurseForgeFile,
	CurseForgeFilesQuery,
	CurseForgeManualDownloadRequired,
	CurseForgeMod,
	CurseForgeModLoader,
	CurseForgeSearchQuery,
	CurseForgeSortField,
	CurseForgeSortOrder,
} from '@/platform/app-lib/curseforge/types'
import { openExternalUrl } from '@/platform/external-links'

const props = withDefaults(
	defineProps<{
		projectType: CurseForgeContentType
		addToInstanceLabel: string
		gameVersions: { version: string }[]
		instance?: GameInstance | null
		active?: boolean
	}>(),
	{
		instance: null,
		active: true,
	},
)

const browse = injectBrowseManager()
const pageSize = computed(() => Math.min(browse.maxResults.value, 50))
const FILES_PAGE_SIZE = 50
const SEARCH_DEBOUNCE_MS = 300
const MOD_LOADER_TYPES = {
	forge: 1,
	fabric: 4,
	quilt: 5,
	neoforge: 6,
} as const
type LoaderFilter = keyof typeof MOD_LOADER_TYPES
const LOADER_FILTERS: LoaderFilter[] = ['forge', 'fabric', 'quilt', 'neoforge']
const LOADER_LABELS: Record<CurseForgeModLoader, string> = {
	1: 'Forge',
	4: 'Fabric',
	5: 'Quilt',
	6: 'NeoForge',
}
function instanceLoaderLabel(loader: string) {
	const normalized = loader.toLowerCase() as keyof typeof MOD_LOADER_TYPES
	return normalized in MOD_LOADER_TYPES
		? LOADER_LABELS[MOD_LOADER_TYPES[normalized]]
		: loader.charAt(0).toUpperCase() + loader.slice(1)
}
type SortKey = 'relevance' | 'popularity' | 'updated' | 'downloads' | 'released'
const SORT_OPTIONS: SortKey[] = ['relevance', 'popularity', 'updated', 'downloads', 'released']
const SORT_CONFIG: Record<
	Exclude<SortKey, 'relevance'>,
	{ sortField: CurseForgeSortField; sortOrder: CurseForgeSortOrder }
> = {
	popularity: { sortField: 2, sortOrder: 'desc' },
	updated: { sortField: 3, sortOrder: 'desc' },
	downloads: { sortField: 6, sortOrder: 'desc' },
	released: { sortField: 11, sortOrder: 'desc' },
}

const messages = defineMessages({
	searchPlaceholder: {
		id: 'app.curseforge.catalog.search-placeholder',
		defaultMessage: 'Search CurseForge...',
	},
	sortLabel: {
		id: 'app.curseforge.catalog.sort-label',
		defaultMessage: 'Sort by',
	},
	sortRelevance: {
		id: 'app.curseforge.catalog.sort.relevance',
		defaultMessage: 'Relevance',
	},
	sortPopularity: {
		id: 'app.curseforge.catalog.sort.popularity',
		defaultMessage: 'Popularity',
	},
	sortUpdated: {
		id: 'app.curseforge.catalog.sort.updated',
		defaultMessage: 'Last updated',
	},
	sortDownloads: {
		id: 'app.curseforge.catalog.sort.downloads',
		defaultMessage: 'Total downloads',
	},
	sortReleased: {
		id: 'app.curseforge.catalog.sort.released',
		defaultMessage: 'Release date',
	},
	resultsCount: {
		id: 'app.curseforge.catalog.results-count',
		defaultMessage: 'Results: {count}',
	},
	loadingResults: {
		id: 'app.curseforge.catalog.loading-results',
		defaultMessage: 'Loading CurseForge content...',
	},
	loadFailedTitle: {
		id: 'app.curseforge.catalog.load-failed-title',
		defaultMessage: 'Could not load CurseForge content',
	},
	missingApiKey: {
		id: 'app.curseforge.catalog.missing-api-key',
		defaultMessage:
			'Add a CurseForge API key in launcher settings to browse and install CurseForge content.',
	},
	openSettings: {
		id: 'app.curseforge.catalog.open-settings',
		defaultMessage: 'Open settings',
	},
	retry: {
		id: 'app.curseforge.catalog.retry',
		defaultMessage: 'Retry',
	},
	noResultsTitle: {
		id: 'app.curseforge.catalog.no-results-title',
		defaultMessage: 'No results found',
	},
	noResultsDescription: {
		id: 'app.curseforge.catalog.no-results-description',
		defaultMessage: 'Try changing your search or filters.',
	},
	noDescription: {
		id: 'app.curseforge.catalog.no-description',
		defaultMessage: 'No description provided.',
	},
	unknownAuthor: {
		id: 'app.curseforge.catalog.unknown-author',
		defaultMessage: 'Unknown author',
	},
	downloads: {
		id: 'app.curseforge.catalog.downloads',
		defaultMessage: '{count} downloads',
	},
	browsingFor: {
		id: 'app.curseforge.catalog.browsing-for',
		defaultMessage: 'Browsing for',
	},
	filtersTitle: {
		id: 'app.curseforge.catalog.filters-title',
		defaultMessage: 'Filters',
	},
	gameVersion: {
		id: 'app.curseforge.catalog.game-version',
		defaultMessage: 'Game version',
	},
	allVersions: {
		id: 'app.curseforge.catalog.all-versions',
		defaultMessage: 'All versions',
	},
	loader: {
		id: 'app.curseforge.catalog.loader',
		defaultMessage: 'Mod loader',
	},
	allLoaders: {
		id: 'app.curseforge.catalog.all-loaders',
		defaultMessage: 'All loaders',
	},
	providedByInstance: {
		id: 'app.curseforge.catalog.provided-by-instance',
		defaultMessage: 'Provided by the instance',
	},
	unlock: {
		id: 'app.curseforge.catalog.unlock',
		defaultMessage: 'Unlock',
	},
	categories: {
		id: 'app.curseforge.catalog.categories',
		defaultMessage: 'Categories',
	},
	categorySearch: {
		id: 'app.curseforge.catalog.category-search',
		defaultMessage: 'Search categories...',
	},
	noCategories: {
		id: 'app.curseforge.catalog.no-categories',
		defaultMessage: 'No categories found.',
	},
	categoriesError: {
		id: 'app.curseforge.catalog.categories-error',
		defaultMessage: 'Could not load categories: {message}',
	},
	loadingCategories: {
		id: 'app.curseforge.catalog.loading-categories',
		defaultMessage: 'Loading categories...',
	},
	install: {
		id: 'app.curseforge.catalog.install',
		defaultMessage: 'Install',
	},
	installing: {
		id: 'app.curseforge.catalog.installing',
		defaultMessage: 'Installing...',
	},
	installed: {
		id: 'app.curseforge.catalog.installed',
		defaultMessage: 'Installed files: {count}',
	},
	installedModpack: {
		id: 'app.curseforge.catalog.installed-modpack',
		defaultMessage: 'Installed modpack: {name}',
	},
	modpackCreatesInstance: {
		id: 'app.curseforge.catalog.modpack-creates-instance',
		defaultMessage:
			'The selected modpack will create a new instance with its own loader and game version.',
	},
	detailsTitle: {
		id: 'app.curseforge.catalog.details-title',
		defaultMessage: 'Project details',
	},
	loadingDetails: {
		id: 'app.curseforge.catalog.loading-details',
		defaultMessage: 'Loading project details...',
	},
	detailsError: {
		id: 'app.curseforge.catalog.details-error',
		defaultMessage: 'Could not load project details: {message}',
	},
	openOnCurseForge: {
		id: 'app.curseforge.catalog.open-on-curseforge',
		defaultMessage: 'Open on CurseForge',
	},
	filesTitle: {
		id: 'app.curseforge.catalog.files-title',
		defaultMessage: 'Versions',
	},
	filesDescription: {
		id: 'app.curseforge.catalog.files-description',
		defaultMessage:
			'Choose an instance and a compatible file. Required dependencies will be installed automatically.',
	},
	targetInstance: {
		id: 'app.curseforge.catalog.target-instance',
		defaultMessage: 'Install to instance',
	},
	chooseInstance: {
		id: 'app.curseforge.catalog.choose-instance',
		defaultMessage: 'Choose an instance',
	},
	noInstances: {
		id: 'app.curseforge.catalog.no-instances',
		defaultMessage: 'No instances found. Create an instance before installing content.',
	},
	noModdedInstances: {
		id: 'app.curseforge.catalog.no-modded-instances',
		defaultMessage:
			'No instances with a supported mod loader found. Create a Fabric, Forge, Quilt, or NeoForge instance to install mods.',
	},
	loadingInstances: {
		id: 'app.curseforge.catalog.loading-instances',
		defaultMessage: 'Loading instances...',
	},
	instancesError: {
		id: 'app.curseforge.catalog.instances-error',
		defaultMessage: 'Could not load instances: {message}',
	},
	loadingFiles: {
		id: 'app.curseforge.catalog.loading-files',
		defaultMessage: 'Loading versions...',
	},
	filesError: {
		id: 'app.curseforge.catalog.files-error',
		defaultMessage: 'Could not load versions: {message}',
	},
	noFiles: {
		id: 'app.curseforge.catalog.no-files',
		defaultMessage: 'No compatible versions were found.',
	},
	release: {
		id: 'app.curseforge.catalog.release-type.release',
		defaultMessage: 'Release',
	},
	beta: {
		id: 'app.curseforge.catalog.release-type.beta',
		defaultMessage: 'Beta',
	},
	alpha: {
		id: 'app.curseforge.catalog.release-type.alpha',
		defaultMessage: 'Alpha',
	},
	otherReleaseType: {
		id: 'app.curseforge.catalog.release-type.other',
		defaultMessage: 'Other',
	},
	gameVersionsLabel: {
		id: 'app.curseforge.catalog.game-versions-label',
		defaultMessage: 'Game versions',
	},
	unknownDate: {
		id: 'app.curseforge.catalog.unknown-date',
		defaultMessage: 'Unknown date',
	},
	fileUnavailable: {
		id: 'app.curseforge.catalog.file-unavailable',
		defaultMessage: 'This file is unavailable for download.',
	},
	selectFile: {
		id: 'app.curseforge.catalog.select-file',
		defaultMessage: 'Select a version to install.',
	},
	selectInstanceFirst: {
		id: 'app.curseforge.catalog.select-instance-first',
		defaultMessage: 'Choose an instance before installing.',
	},
	manualTitle: {
		id: 'app.curseforge.catalog.manual-download.title',
		defaultMessage: 'Manual download required',
	},
	manualDescription: {
		id: 'app.curseforge.catalog.manual-download.description',
		defaultMessage:
			'A required file cannot be downloaded automatically because the author has disabled third-party downloads. Open the CurseForge file page to download it in your browser, then add it to the instance manually.',
	},
	openFilePage: {
		id: 'app.curseforge.catalog.manual-download.open-file-page',
		defaultMessage: 'Open file page',
	},
	openModPage: {
		id: 'app.curseforge.catalog.manual-download.open-project-page',
		defaultMessage: 'Open project page',
	},
	close: {
		id: 'app.curseforge.catalog.close',
		defaultMessage: 'Close',
	},
	openLinkFailed: {
		id: 'app.curseforge.catalog.open-link-failed',
		defaultMessage: 'Could not open the CurseForge page in the browser.',
	},
})

const { formatMessage } = useVIntl()
const { addNotification, handleError } = injectNotificationManager()
const queryClient = useQueryClient()
const settingsModal = injectAppSettingsModal(null)

const searchInput = browse.query
const debouncedSearch = ref(searchInput.value.trim())
const sortKey = ref<SortKey>('relevance')
const selectedFilters = ref<FilterValue[]>([])
const overriddenProvidedFilterTypes = ref<string[]>([])
const toggledGroups = ref<string[]>([])
const pageIndex = ref(0)
let searchDebounceTimer: ReturnType<typeof setTimeout> | undefined

function sortOptionLabel(option: unknown) {
	switch (option) {
		case 'relevance':
			return formatMessage(messages.sortRelevance)
		case 'popularity':
			return formatMessage(messages.sortPopularity)
		case 'updated':
			return formatMessage(messages.sortUpdated)
		case 'downloads':
			return formatMessage(messages.sortDownloads)
		case 'released':
			return formatMessage(messages.sortReleased)
		default:
			return String(option)
	}
}
const sortOptions = computed(() =>
	SORT_OPTIONS.map((name) => ({ name, display: sortOptionLabel(name) })),
)
const currentSort = computed({
	get: () =>
		sortOptions.value.find((option) => option.name === sortKey.value) ?? sortOptions.value[0],
	set: (option: SortType) => {
		const key = SORT_OPTIONS.find((key) => key === option.name)
		if (key) sortKey.value = key
	},
})

function loaderFilterForInstance(loader: string): LoaderFilter | null {
	const normalizedLoader = loader.toLowerCase() as keyof typeof MOD_LOADER_TYPES
	return normalizedLoader in MOD_LOADER_TYPES ? normalizedLoader : null
}

const providedFilters = computed<FilterValue[]>(() => {
	const filters: FilterValue[] = []
	for (const filter of browse.providedFilters?.value ?? []) {
		if (filter.type === 'game_version') filters.push(filter)
		if (filter.type === 'mod_loader' && props.projectType === 'mod') {
			const loader = loaderFilterForInstance(filter.option)
			if (loader) {
				const id = MOD_LOADER_TYPES[loader]
				filters.push({ type: 'mod_loader', option: String(id), formatted_name: LOADER_LABELS[id] })
			}
		}
	}
	return filters
})
const supportedProjectType = computed<ProjectType>(() =>
	props.projectType === 'shaderpack' ? 'shader' : props.projectType,
)
const gameVersionFilterType = computed<FilterType>(() => {
	const shared = browse.filters.value.find((filter) => filter.id === 'game_version')
	if (shared) return shared
	const versions = props.gameVersions.map((version) => version.version).filter(Boolean)
	if (props.instance?.game_version && !versions.includes(props.instance.game_version)) {
		versions.unshift(props.instance.game_version)
	}
	return {
		id: 'game_version',
		formatted_name: formatMessage(messages.gameVersion),
		options: versions.map<FilterOption>((version) => ({
			id: version,
			formatted_name: version,
			method: 'or',
			value: version,
		})),
		supported_project_types: [supportedProjectType.value],
		query_param: 'game_version',
		supports: ['include'],
		searchable: true,
		display: 'scrollable',
	}
})
const loaderFilterType = computed<FilterType | null>(() => {
	if (props.projectType !== 'mod') return null
	const shared = browse.filters.value.find((filter) => filter.id === 'mod_loader')
	return {
		id: 'mod_loader',
		formatted_name: shared?.formatted_name ?? formatMessage(messages.loader),
		options: LOADER_FILTERS.map<FilterOption>((loader) => ({
			id: String(MOD_LOADER_TYPES[loader]),
			icon: shared?.options.find((option) => option.id === loader)?.icon,
			formatted_name: LOADER_LABELS[MOD_LOADER_TYPES[loader]],
			method: 'or',
			value: String(MOD_LOADER_TYPES[loader]),
		})),
		supported_project_types: [supportedProjectType.value],
		query_param: 'mod_loader',
		supports: ['include'],
		searchable: false,
		display: 'all',
	}
})
const categoriesQuery = useQuery(
	computed(() => ({
		...curseForgeCategoriesQueryOptions(props.projectType),
		enabled: props.active,
	})),
)
const categories = computed(() =>
	[...(categoriesQuery.data.value ?? [])].sort((a, b) => a.name.localeCompare(b.name)),
)
const categoriesErrorMessage = computed(() =>
	categoriesQuery.isError.value ? getCurseForgeErrorMessage(categoriesQuery.error.value) : '',
)
const categoryFilterType = computed<FilterType | null>(() => {
	if (!categories.value.length) return null
	return {
		id: 'category_curseforge',
		formatted_name: formatCategoryHeader(formatMessage, 'categories'),
		options: categories.value.map<FilterOption>((category) => ({
			id: String(category.id),
			formatted_name: category.name,
			method: 'or',
			value: String(category.id),
		})),
		supported_project_types: [supportedProjectType.value],
		query_param: 'categories',
		supports: ['include'],
		searchable: true,
		display: 'scrollable',
	}
})
const filterTypes = computed<FilterType[]>(() => {
	const filters = [gameVersionFilterType.value]
	if (loaderFilterType.value) filters.push(loaderFilterType.value)
	if (categoryFilterType.value) filters.push(categoryFilterType.value)
	return filters
})

function effectiveFilterOption(type: string) {
	const provided = providedFilters.value.find((filter) => filter.type === type)
	if (provided && !overriddenProvidedFilterTypes.value.includes(type)) {
		return provided.option
	}
	return selectedFilters.value.find((filter) => filter.type === type && !filter.negative)?.option
}

const selectedVersionFilter = computed(() => effectiveFilterOption('game_version'))
const selectedLoaderType = computed<CurseForgeModLoader | undefined>(() => {
	if (props.projectType !== 'mod') return undefined
	const loader = Number(effectiveFilterOption('mod_loader'))
	return loader === 1 || loader === 4 || loader === 5 || loader === 6 ? loader : undefined
})
const selectedCategoryIds = computed(() =>
	selectedFilters.value
		.filter((filter) => filter.type === 'category_curseforge' && !filter.negative)
		.map((filter) => Number(filter.option))
		.filter(Number.isInteger),
)

const searchParams = computed<CurseForgeSearchQuery>(() => {
	const params: CurseForgeSearchQuery = {
		projectType: props.projectType,
		searchFilter: debouncedSearch.value || undefined,
		gameVersion: selectedVersionFilter.value,
		categoryIds: selectedCategoryIds.value.length ? selectedCategoryIds.value : undefined,
		index: pageIndex.value,
		pageSize: pageSize.value,
	}
	if (props.projectType === 'mod') params.modLoaderType = selectedLoaderType.value
	// The Core API defaults to recent uploads, not search relevance.
	const sort = SORT_CONFIG[sortKey.value === 'relevance' ? 'popularity' : sortKey.value]
	params.sortField = sort.sortField
	params.sortOrder = sort.sortOrder
	return params
})
watch(
	() => [props.instance?.id, props.instance?.game_version, props.instance?.loader] as const,
	() => {
		selectedFilters.value = selectedFilters.value.filter(
			(filter) => filter.type !== 'game_version' && filter.type !== 'mod_loader',
		)
		overriddenProvidedFilterTypes.value = overriddenProvidedFilterTypes.value.filter(
			(type) => type !== 'game_version' && type !== 'mod_loader',
		)
		pageIndex.value = 0
	},
	{ immediate: true },
)
watch(
	() => props.projectType,
	(newType, oldType) => {
		if (newType === oldType) return
		selectedFilters.value = selectedFilters.value.filter(
			(filter) =>
				filter.type === 'game_version' || (newType === 'mod' && filter.type === 'mod_loader'),
		)
		overriddenProvidedFilterTypes.value = overriddenProvidedFilterTypes.value.filter(
			(type) => type === 'game_version' || (newType === 'mod' && type === 'mod_loader'),
		)
		pageIndex.value = 0
	},
)
watch([selectedFilters, overriddenProvidedFilterTypes, sortKey, pageSize], () => {
	pageIndex.value = 0
})

const searchQuery = useQuery(
	computed(() => ({
		...curseForgeSearchQueryOptions(searchParams.value),
		enabled: props.active,
		placeholderData: keepPreviousData,
	})),
)
const searchResults = computed(() => {
	const results = searchQuery.data.value?.data ?? []
	const term = debouncedSearch.value.trim().toLowerCase()
	if (sortKey.value !== 'relevance' || !term) return results
	function rank(mod: CurseForgeMod) {
		const name = mod.name.toLowerCase()
		if (name === term || name === 'the ' + term) return 0
		if (name.startsWith(term)) return 1
		return name.includes(term) ? 2 : 3
	}
	return [...results].sort((a, b) => rank(a) - rank(b))
})
const totalCount = computed(() => searchQuery.data.value?.pagination.totalCount ?? 0)
const searchPageCount = computed(() => Math.max(1, Math.ceil(totalCount.value / pageSize.value)))
const searchPage = computed(() => Math.floor(pageIndex.value / pageSize.value) + 1)
const searchErrorMessage = computed(() =>
	searchQuery.isError.value ? getCurseForgeErrorMessage(searchQuery.error.value) : '',
)
const isMissingApiKey = computed(
	() =>
		searchQuery.isError.value &&
		getCurseForgeErrorCode(searchQuery.error.value) === 'curseforge_api_key_missing',
)

watch(searchInput, (value) => {
	if (searchDebounceTimer) clearTimeout(searchDebounceTimer)
	searchDebounceTimer = setTimeout(() => {
		debouncedSearch.value = value.trim()
		searchDebounceTimer = undefined
	}, SEARCH_DEBOUNCE_MS)
})
watch(debouncedSearch, () => {
	pageIndex.value = 0
})
onBeforeUnmount(() => {
	if (searchDebounceTimer) clearTimeout(searchDebounceTimer)
})

async function changeSearchPage(page: number) {
	pageIndex.value = Math.max(0, page - 1) * pageSize.value
	await nextTick()
	browse.onFilterChange()
}

function retrySearch() {
	void searchQuery.refetch()
}

function openSettings() {
	settingsModal?.showCurseForgeSettings()
}

const compactNumberFormatter = new Intl.NumberFormat(undefined, {
	notation: 'compact',
	maximumFractionDigits: 1,
})
const dateFormatter = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' })

function formatDownloads(count: number) {
	return formatMessage(messages.downloads, { count: compactNumberFormatter.format(count) })
}

function formatDate(value: string | undefined) {
	if (!value) return formatMessage(messages.unknownDate)
	const date = new Date(value)
	return Number.isNaN(date.getTime())
		? formatMessage(messages.unknownDate)
		: dateFormatter.format(date)
}

function formatFileSize(bytes: number) {
	if (!Number.isFinite(bytes) || bytes <= 0) return '0 B'
	const units = ['B', 'KB', 'MB', 'GB']
	let value = bytes
	let unitIndex = 0
	while (value >= 1024 && unitIndex < units.length - 1) {
		value /= 1024
		unitIndex++
	}
	return `${value.toFixed(unitIndex === 0 ? 0 : 1)} ${units[unitIndex]}`
}

function releaseTypeLabel(releaseType: number) {
	if (releaseType === 1) return formatMessage(commonMessages.release)
	if (releaseType === 2) return formatMessage(commonMessages.beta)
	if (releaseType === 3) return formatMessage(commonMessages.alpha)
	return formatMessage(messages.otherReleaseType)
}

function releaseTypeClass(releaseType: number) {
	if (releaseType === 1) return 'text-green'
	if (releaseType === 2) return 'text-orange'
	if (releaseType === 3) return 'text-red'
	return 'text-secondary'
}

function hideBrokenImage(event: Event) {
	const image = event.currentTarget as HTMLImageElement | null
	if (image) image.style.display = 'none'
}

function modIconUrl(mod: CurseForgeMod) {
	return mod.logo?.thumbnailUrl || mod.logo?.url || undefined
}

function modAuthor(mod: CurseForgeMod) {
	const names = mod.authors?.map((author) => author.name).filter(Boolean) ?? []
	return { name: names.length ? names.join(', ') : formatMessage(messages.unknownAuthor) }
}

function modTags(mod: CurseForgeMod) {
	const loaders = new Set<string>()
	const versions = new Set<string>()
	for (const index of mod.latestFilesIndexes ?? []) {
		if (index.modLoader && index.modLoader in LOADER_LABELS) {
			loaders.add(LOADER_LABELS[index.modLoader as CurseForgeModLoader])
		}
		if (index.gameVersion) versions.add(index.gameVersion)
	}
	return [...loaders, ...versions]
}

function modPageUrl(mod: CurseForgeMod) {
	return mod.links.websiteUrl || `https://www.curseforge.com/projects/${mod.id}`
}

const modModalRef = ref<InstanceType<typeof NewModal> | null>(null)
const manualModalRef = ref<InstanceType<typeof NewModal> | null>(null)
const selectedModId = ref<number | null>(null)
const selectedModPreview = ref<CurseForgeMod | null>(null)
const selectedFileId = ref<number | null>(null)
const filesPageIndex = ref(0)
const manualDownloadInfo = ref<CurseForgeManualDownloadRequired | null>(null)

const isModpack = computed(() => props.projectType === 'modpack')
const instancesQuery = useQuery(instanceListQueryOptions())
const contentQuery = useQuery(
	computed(() => ({
		...instanceContentQueryOptions(props.instance?.id ?? ''),
		enabled: props.active && !!props.instance && !isModpack.value,
	})),
)
const installedProjects = computed(
	() => new Set(contentQuery.data.value?.contentItems?.map((item) => item.project?.id)),
)
const installedNames = computed(
	() =>
		new Set(
			(contentQuery.data.value?.contentItems ?? []).map((item) =>
				item.file_name.replace(/\.disabled$/, ''),
			),
		),
)
const installedPacks = computed(
	() =>
		new Set(
			(instancesQuery.data.value ?? []).flatMap(({ link }) =>
				link?.type === 'curseforge_modpack' ? [link.mod_id] : [],
			),
		),
)
const recentlyInstalled = ref(new Map<number, string>())
watch(
	() => props.instance?.id,
	() => recentlyInstalled.value.clear(),
)
function isInstalled(mod: CurseForgeMod) {
	if (isModpack.value) return installedPacks.value.has(mod.id)
	if (!props.instance) return false
	if (installedProjects.value.has('cf:' + mod.id)) return true
	const recent = recentlyInstalled.value.get(mod.id)
	return (
		!!(recent && installedNames.value.has(recent)) ||
		(mod.latestFilesIndexes ?? []).some(
			(file) => file.filename && installedNames.value.has(file.filename),
		)
	)
}
const visibleResults = computed(() =>
	browse.hideInstalled?.value
		? searchResults.value.filter((mod) => !isInstalled(mod))
		: searchResults.value,
)
provideBrowseManager({
	...browse,
	filters: filterTypes,
	currentFilters: selectedFilters,
	toggledGroups,
	overriddenProvidedFilterTypes,
	providedFilters,
	effectiveSortTypes: sortOptions,
	effectiveCurrentSortType: currentSort,
	loading: searchQuery.isPending,
	refreshing: searchQuery.isFetching,
	totalHits: totalCount,
	currentPage: searchPage,
	pageCount: searchPageCount,
	maxResults: computed({
		get: () => pageSize.value,
		set: (value: number) => {
			browse.maxResults.value = value
		},
	}),
	maxResultsOptions: computed(() => [5, 10, 15, 20, 50]),
	setPage: changeSearchPage,
	linkOverridesAdvancedPrefs: computed(() => false),
})
const installableInstances = computed(() => {
	if (isModpack.value) return []
	const instances = instancesQuery.data.value ?? []
	if (props.projectType === 'mod') {
		return instances.filter((instance) => loaderFilterForInstance(instance.loader) !== null)
	}
	return instances
})
const instanceOptions = computed(() => installableInstances.value.map((instance) => instance.id))
const selectedInstanceId = ref<string>('')
const selectedInstance = computed(
	() =>
		installableInstances.value.find((instance) => instance.id === selectedInstanceId.value) ?? null,
)
const targetInstanceError = computed(() =>
	instancesQuery.isError.value ? getCurseForgeErrorMessage(instancesQuery.error.value) : '',
)

function instanceOptionLabel(option: unknown) {
	const instance = installableInstances.value.find((candidate) => candidate.id === String(option))
	return instance
		? `${instance.name} (${instance.game_version} · ${instanceLoaderLabel(instance.loader)})`
		: formatMessage(messages.chooseInstance)
}
const instanceSelectOptions = computed(() =>
	instanceOptions.value.map((value) => ({ value, label: instanceOptionLabel(value) })),
)

watch(
	[installableInstances, () => props.instance?.id],
	([instances, preferredInstanceId]) => {
		if (preferredInstanceId && instances.some((instance) => instance.id === preferredInstanceId)) {
			selectedInstanceId.value = preferredInstanceId
			return
		}
		if (
			selectedInstanceId.value &&
			instances.some((instance) => instance.id === selectedInstanceId.value)
		) {
			return
		}
		selectedInstanceId.value = ''
	},
	{ immediate: true },
)

const choosingInstance = ref(false)
const detailsQueryEnabled = computed(
	() => props.active && !choosingInstance.value && selectedModId.value !== null,
)
const modQuery = useQuery(
	computed(() => ({
		...curseForgeModQueryOptions(selectedModId.value),
		enabled: detailsQueryEnabled.value,
	})),
)
const filesParams = computed<CurseForgeFilesQuery>(() => {
	const instance = isModpack.value ? null : selectedInstance.value
	const instanceLoaderType =
		props.projectType === 'mod' && instance ? loaderFilterForInstance(instance.loader) : null
	const modLoaderType =
		props.projectType !== 'mod'
			? undefined
			: instanceLoaderType
				? MOD_LOADER_TYPES[instanceLoaderType]
				: selectedLoaderType.value
	return {
		gameVersion: instance?.game_version || selectedVersionFilter.value,
		modLoaderType,
		index: filesPageIndex.value,
		pageSize: FILES_PAGE_SIZE,
	}
})
const filesQuery = useQuery(
	computed(() => ({
		...curseForgeModFilesQueryOptions(selectedModId.value, filesParams.value),
		enabled: detailsQueryEnabled.value,
	})),
)
const displayMod = computed(() => modQuery.data.value ?? selectedModPreview.value)
const modalHeader = computed(() => displayMod.value?.name ?? formatMessage(messages.detailsTitle))
const modErrorMessage = computed(() =>
	modQuery.isError.value ? getCurseForgeErrorMessage(modQuery.error.value) : '',
)
const files = computed(() => filesQuery.data.value?.data ?? [])
const filesTotalCount = computed(
	() => filesQuery.data.value?.pagination.totalCount ?? files.value.length,
)
const filesPageCount = computed(() =>
	Math.max(1, Math.ceil(filesTotalCount.value / FILES_PAGE_SIZE)),
)
const filesPage = computed(() => Math.floor(filesPageIndex.value / FILES_PAGE_SIZE) + 1)
const filesErrorMessage = computed(() =>
	filesQuery.isError.value ? getCurseForgeErrorMessage(filesQuery.error.value) : '',
)
const selectedFile = computed(
	() => files.value.find((file) => file.id === selectedFileId.value) ?? null,
)
const fileFilterVersion = computed(() => filesParams.value.gameVersion)
const fileFilterLoaderLabel = computed(() => {
	const loaderType = filesParams.value.modLoaderType
	return loaderType ? LOADER_LABELS[loaderType] : undefined
})

watch(
	[
		selectedInstanceId,
		selectedVersionFilter,
		selectedLoaderType,
		() => props.projectType,
		() => props.instance?.id,
	],
	() => {
		selectedFileId.value = null
		filesPageIndex.value = 0
	},
)
watch(
	[files, selectedFileId],
	([availableFiles, currentFileId]) => {
		if (currentFileId !== null && availableFiles.some((file) => file.id === currentFileId)) {
			return
		}
		const preferredFile =
			availableFiles.find((file) => file.isAvailable !== false && !!file.downloadUrl) ??
			availableFiles.find((file) => file.isAvailable !== false) ??
			availableFiles[0]
		selectedFileId.value = preferredFile?.id ?? null
	},
	{ immediate: true },
)

function openDetails(mod: CurseForgeMod, chooseOnly = false) {
	choosingInstance.value = chooseOnly
	selectedModId.value = mod.id
	selectedModPreview.value = mod
	selectedFileId.value = null
	filesPageIndex.value = 0
	if (
		!isModpack.value &&
		props.instance &&
		installableInstances.value.some((instance) => instance.id === props.instance?.id)
	) {
		selectedInstanceId.value = props.instance.id
	}
	void nextTick(() => modModalRef.value?.show())
}

function changeFilesPage(page: number) {
	filesPageIndex.value = (page - 1) * FILES_PAGE_SIZE
}

function selectFile(file: CurseForgeFile) {
	selectedFileId.value = file.id
}

const installMutation = useMutation({
	mutationFn: async (variables: {
		instanceId?: string
		modId: number
		fileId?: number
		pack?: boolean
	}) => {
		if (!variables.pack) {
			if (!variables.instanceId) throw new Error(formatMessage(messages.selectInstanceFirst))
			return installCurseForgeMod(variables.instanceId, variables.modId, variables.fileId)
		}
		let fileId = variables.fileId
		if (!fileId) {
			const page = await getCurseForgeModFiles(variables.modId, {
				gameVersion: selectedVersionFilter.value,
				pageSize: FILES_PAGE_SIZE,
			})
			const available = page.data
				.filter((file) => file.isAvailable !== false && !file.isServerPack)
				.sort((a, b) => (b.fileDate ?? '').localeCompare(a.fileDate ?? '') || b.id - a.id)
			fileId = (available.find((file) => file.releaseType === 1) ?? available[0])?.id
		}
		if (!fileId) throw new Error(formatMessage(messages.noFiles))
		return installCurseForgeModpack(variables.modId, fileId)
	},
	onSuccess: (result, variables) => {
		if (selectedModId.value === variables.modId) modModalRef.value?.hide()
		if (variables.instanceId && variables.instanceId === props.instance?.id) {
			for (const file of result.installed) recentlyInstalled.value.set(file.modId, file.fileName)
		}
		if ('instanceId' in result) {
			addNotification({
				type: 'success',
				title: formatMessage(messages.installedModpack, { name: result.name }),
			})
			if (result.manualDownloads.length) {
				manualDownloadInfo.value = result.manualDownloads[0]
				void nextTick(() => manualModalRef.value?.show())
			}
		} else {
			addNotification({
				type: 'success',
				title: formatMessage(messages.installed, { count: result.installed.length }),
			})
		}
		void queryClient.invalidateQueries({ queryKey: instanceKeys.all })
	},
	onError: (error) => {
		const manualDownload = getManualDownloadRequired(error)
		if (manualDownload) {
			manualDownloadInfo.value = manualDownload
			void nextTick(() => manualModalRef.value?.show())
			return
		}
		handleError(new Error(getCurseForgeErrorMessage(error)))
	},
})
const installing = computed(() => installMutation.isPending.value)
function quickInstall(mod: CurseForgeMod) {
	if (installing.value) return
	if (!isModpack.value && !props.instance) return openDetails(mod, true)
	installMutation.mutate({ instanceId: props.instance?.id, modId: mod.id, pack: isModpack.value })
}
const canInstall = computed(
	() =>
		(isModpack.value || !!selectedInstance.value) &&
		(choosingInstance.value ||
			(!!selectedFile.value && selectedFile.value.isAvailable !== false)) &&
		!installing.value,
)
const installHint = computed(() => {
	if (isModpack.value) {
		if (!selectedFile.value) return formatMessage(messages.selectFile)
		if (selectedFile.value.isAvailable === false) return formatMessage(messages.fileUnavailable)
		return formatMessage(messages.modpackCreatesInstance)
	}
	if (instancesQuery.isPending.value) return formatMessage(messages.loadingInstances)
	if (!installableInstances.value.length) {
		return formatMessage(
			props.projectType === 'mod' ? messages.noModdedInstances : messages.noInstances,
		)
	}
	if (!selectedInstance.value) return formatMessage(messages.selectInstanceFirst)
	if (choosingInstance.value) return ''
	if (!selectedFile.value) return formatMessage(messages.selectFile)
	if (selectedFile.value.isAvailable === false) return formatMessage(messages.fileUnavailable)
	return ''
})

async function installSelectedFile() {
	const instance = selectedInstance.value
	if (choosingInstance.value && instance && selectedModId.value && canInstall.value) {
		installMutation.mutate({ instanceId: instance.id, modId: selectedModId.value })
		return
	}
	const file = selectedFile.value
	if (!file || !canInstall.value || (!isModpack.value && !instance)) return
	await installMutation
		.mutateAsync({
			instanceId: isModpack.value ? undefined : instance?.id,
			modId: file.modId,
			fileId: file.id,
			pack: isModpack.value,
		})
		.catch(() => {})
}

async function openExternalLink(url: string) {
	try {
		await openExternalUrl(url)
	} catch {
		handleError(new Error(formatMessage(messages.openLinkFailed)))
	}
}

function openManualFilePage() {
	if (manualDownloadInfo.value?.fileUrl) void openExternalLink(manualDownloadInfo.value.fileUrl)
}

function openManualModPage() {
	if (manualDownloadInfo.value?.modUrl) void openExternalLink(manualDownloadInfo.value.modUrl)
}

function resetManualDownload() {
	manualDownloadInfo.value = null
}

watch(
	() => props.active,
	(isActive) => {
		if (isActive) return
		modModalRef.value?.hide()
		manualModalRef.value?.hide()
	},
)
</script>

<template>
	<template v-if="active">
		<BrowsePageLayout>
			<template #results>
				<Admonition
					v-if="searchQuery.isError.value"
					type="warning"
					:header="formatMessage(messages.loadFailedTitle)"
				>
					{{ isMissingApiKey ? formatMessage(messages.missingApiKey) : searchErrorMessage }}
					<template #actions>
						<div class="flex flex-wrap gap-2">
							<Button v-if="isMissingApiKey" type="colored" color="brand" @click="openSettings">
								{{ formatMessage(messages.openSettings) }}
							</Button>
							<Button
								type="outlined"
								color="brand"
								:loading="searchQuery.isFetching.value"
								@click="retrySearch"
							>
								{{ formatMessage(commonMessages.retryButton) }}
							</Button>
						</div>
					</template>
				</Admonition>
				<div
					v-else-if="!visibleResults.length"
					class="card-surface flex flex-col items-center gap-2 p-10 text-center"
				>
					<div class="grid size-12 place-items-center rounded-xl bg-surface-4 text-secondary">
						<BoxIcon class="size-6" aria-hidden="true" />
					</div>
					<h3 class="m-0 text-lg font-semibold text-contrast">
						{{ formatMessage(messages.noResultsTitle) }}
					</h3>
					<p class="m-0 text-secondary">{{ formatMessage(messages.noResultsDescription) }}</p>
				</div>
				<template v-else>
					<ProjectCardList :layout="browse.effectiveLayout.value">
						<ProjectCard
							v-for="mod in visibleResults"
							:key="mod.id"
							:layout="browse.effectiveLayout.value"
							:link="() => openDetails(mod)"
							:icon-url="modIconUrl(mod)"
							:title="mod.name"
							:author="modAuthor(mod)"
							:summary="mod.summary || formatMessage(messages.noDescription)"
							:tags="modTags(mod)"
							:downloads="mod.downloadCount"
							:date-updated="mod.dateModified || undefined"
							:deprioritized-tags="browse.deprioritizedTags.value"
							:exclude-loaders="browse.excludeLoaders.value"
						>
							<template #actions>
								<Button
									type="outlined"
									class="!text-brand [&>svg]:!text-brand !shadow-[inset_0_0_0_1px_var(--color-brand)]"
									:disabled="installing || (!isModpack && isInstalled(mod))"
									:loading="installing && installMutation.variables.value?.modId === mod.id"
									@click.stop="quickInstall(mod)"
								>
									<CheckIcon v-if="!isModpack && isInstalled(mod)" />
									<PlusIcon v-else />
									{{
										!isModpack && isInstalled(mod)
											? formatMessage(commonMessages.installedLabel)
											: instance || isModpack
												? formatMessage(commonMessages.installButton)
												: addToInstanceLabel
									}}
								</Button>
							</template>
						</ProjectCard>
					</ProjectCardList>
				</template>
			</template>
		</BrowsePageLayout>
		<Teleport to="#sidebar-teleport-target">
			<BrowseSidebar />
			<div v-if="categoriesQuery.isPending.value" class="flex flex-col gap-3 px-4 py-3">
				<div class="h-5 w-32 animate-pulse rounded-lg bg-surface-4" />
				<div class="flex items-center gap-2 text-sm text-secondary">
					<SpinnerIcon class="size-4 animate-spin" aria-hidden="true" />
					{{ formatMessage(messages.loadingCategories) }}
				</div>
			</div>
			<div
				v-else-if="categoriesQuery.isError.value"
				class="m-3 flex flex-col items-start gap-2 rounded-xl bg-surface-4 p-3 text-sm"
			>
				<p class="m-0 text-red">
					{{ formatMessage(messages.categoriesError, { message: categoriesErrorMessage }) }}
				</p>
				<Button type="outlined" color="brand" size="sm" @click="categoriesQuery.refetch()">
					{{ formatMessage(commonMessages.retryButton) }}
				</Button>
			</div>
		</Teleport>

		<NewModal ref="modModalRef" :header="modalHeader" max-width="56rem" scrollable>
			<div class="flex flex-col gap-5">
				<div v-if="displayMod" class="flex flex-col gap-4 sm:flex-row">
					<div
						class="relative grid size-24 shrink-0 place-items-center overflow-hidden rounded-xl bg-surface-4 text-secondary"
					>
						<BoxIcon class="size-10" aria-hidden="true" />
						<img
							v-if="displayMod.logo?.thumbnailUrl || displayMod.logo?.url"
							:src="displayMod.logo.thumbnailUrl || displayMod.logo.url || undefined"
							alt=""
							class="absolute inset-0 size-full object-cover"
							@error="hideBrokenImage"
						/>
					</div>
					<div class="flex min-w-0 flex-1 flex-col gap-2">
						<p class="m-0 whitespace-pre-line text-contrast">
							{{ displayMod.summary || formatMessage(messages.noDescription) }}
						</p>
						<div class="flex flex-wrap items-center gap-x-4 gap-y-1 text-sm text-secondary">
							<span>{{ modAuthor(displayMod).name }}</span>
							<span class="flex items-center gap-1">
								<DownloadIcon class="size-4" aria-hidden="true" />
								{{ formatDownloads(displayMod.downloadCount) }}
							</span>
						</div>
						<div>
							<Button
								type="outlined"
								color="brand"
								size="sm"
								@click="openExternalLink(modPageUrl(displayMod))"
							>
								<ExternalIcon class="size-4" aria-hidden="true" />
								{{ formatMessage(messages.openOnCurseForge) }}
							</Button>
						</div>
					</div>
				</div>
				<div v-else-if="modQuery.isPending.value" class="flex items-center gap-2 text-secondary">
					<SpinnerIcon class="size-5 animate-spin" aria-hidden="true" />
					{{ formatMessage(messages.loadingDetails) }}
				</div>
				<Admonition
					v-if="modQuery.isError.value"
					type="warning"
					:header="formatMessage(messages.detailsTitle)"
				>
					{{ formatMessage(messages.detailsError, { message: modErrorMessage }) }}
				</Admonition>

				<div class="h-px w-full bg-surface-5" />

				<div class="flex flex-col gap-3">
					<div v-if="!choosingInstance">
						<h3 class="m-0 text-lg font-bold text-contrast">
							{{ formatMessage(messages.filesTitle) }}
						</h3>
						<p class="m-0 mt-1 text-sm text-secondary">
							{{ formatMessage(messages.filesDescription) }}
						</p>
					</div>

					<div v-if="!isModpack" class="flex max-w-md flex-col gap-1">
						<span class="text-sm font-medium text-secondary">
							{{ formatMessage(messages.targetInstance) }}
						</span>
						<Combobox
							v-model="selectedInstanceId"
							class="!w-full"
							:options="instanceSelectOptions"
							:placeholder="formatMessage(messages.chooseInstance)"
							:disabled="instancesQuery.isPending.value || !installableInstances.length"
							searchable
						/>
						<p
							v-if="instancesQuery.isPending.value"
							class="m-0 mt-1 flex items-center gap-1 text-xs text-secondary"
						>
							<SpinnerIcon class="size-3.5 animate-spin" aria-hidden="true" />
							{{ formatMessage(messages.loadingInstances) }}
						</p>
						<p v-else-if="instancesQuery.isError.value" class="m-0 mt-1 text-xs text-red">
							{{ formatMessage(messages.instancesError, { message: targetInstanceError }) }}
						</p>
						<p v-else-if="!installableInstances.length" class="m-0 mt-1 text-xs text-secondary">
							{{
								formatMessage(
									projectType === 'mod' ? messages.noModdedInstances : messages.noInstances,
								)
							}}
						</p>
					</div>
					<p
						v-else
						class="m-0 rounded-xl border border-solid border-surface-5 bg-surface-4 p-3 text-sm text-secondary"
					>
						{{ formatMessage(messages.modpackCreatesInstance) }}
					</p>

					<div
						v-if="fileFilterVersion || fileFilterLoaderLabel"
						class="flex flex-wrap items-center gap-2 text-xs text-secondary"
					>
						<span
							v-if="fileFilterVersion"
							class="rounded-full bg-surface-4 px-2.5 py-1 font-medium"
						>
							{{ fileFilterVersion }}
						</span>
						<span
							v-if="fileFilterLoaderLabel"
							class="rounded-full bg-surface-4 px-2.5 py-1 font-medium"
						>
							{{ fileFilterLoaderLabel }}
						</span>
					</div>

					<template v-if="!choosingInstance">
						<div
							v-if="filesQuery.isPending.value"
							class="flex items-center gap-2 p-4 text-secondary"
						>
							<SpinnerIcon class="size-5 animate-spin" aria-hidden="true" />
							{{ formatMessage(messages.loadingFiles) }}
						</div>
						<Admonition
							v-else-if="filesQuery.isError.value"
							type="warning"
							:header="formatMessage(messages.filesTitle)"
						>
							{{ formatMessage(messages.filesError, { message: filesErrorMessage }) }}
						</Admonition>
						<p
							v-else-if="!files.length"
							class="m-0 rounded-xl bg-surface-4 p-4 text-sm text-secondary"
						>
							{{ formatMessage(messages.noFiles) }}
						</p>
						<div v-else class="flex flex-col gap-2">
							<button
								v-for="file in files"
								:key="file.id"
								type="button"
								class="flex w-full items-start gap-3 rounded-xl border-2 p-3 text-left transition-colors"
								:class="
									selectedFileId === file.id
										? 'border-brand bg-brand-highlight'
										: 'border-surface-5 hover:border-surface-4'
								"
								:aria-pressed="selectedFileId === file.id"
								@click="selectFile(file)"
							>
								<span
									class="mt-0.5 grid size-5 shrink-0 place-items-center rounded-full border-2"
									:class="selectedFileId === file.id ? 'border-brand' : 'border-surface-4'"
								>
									<span v-if="selectedFileId === file.id" class="size-2.5 rounded-full bg-brand" />
								</span>
								<div class="min-w-0 flex-1">
									<div class="flex flex-wrap items-center gap-2">
										<span class="font-semibold text-contrast">
											{{ file.displayName || file.fileName }}
										</span>
										<span
											class="rounded-full bg-surface-4 px-2 py-0.5 text-xs font-medium"
											:class="releaseTypeClass(file.releaseType)"
										>
											{{ releaseTypeLabel(file.releaseType) }}
										</span>
										<span
											v-if="file.isAvailable === false"
											class="rounded-full bg-surface-4 px-2 py-0.5 text-xs font-medium text-red"
										>
											{{ formatMessage(messages.fileUnavailable) }}
										</span>
									</div>
									<p class="m-0 mt-1 break-all text-xs text-secondary">
										{{ file.fileName }} · {{ formatFileSize(file.fileLength) }} ·
										{{ formatDate(file.fileDate || undefined) }}
									</p>
									<p class="m-0 mt-1 text-xs text-secondary">
										{{ formatMessage(messages.gameVersionsLabel) }}:
										{{ file.gameVersions.join(', ') }}
									</p>
								</div>
							</button>
							<div v-if="filesPageCount > 1" class="flex justify-center">
								<Pagination
									:page="filesPage"
									:count="filesPageCount"
									@switch-page="changeFilesPage"
								/>
							</div>
						</div>
					</template>
				</div>
			</div>
			<template #actions>
				<div class="flex flex-wrap items-center justify-between gap-3">
					<span class="text-sm text-secondary">{{ installHint }}</span>
					<Button
						type="colored"
						color="brand"
						size="lg"
						:disabled="!canInstall"
						:loading="installing"
						@click="installSelectedFile"
					>
						<DownloadIcon v-if="!installing" class="size-5" aria-hidden="true" />
						{{ formatMessage(installing ? messages.installing : commonMessages.installButton) }}
					</Button>
				</div>
			</template>
		</NewModal>

		<NewModal
			ref="manualModalRef"
			:header="formatMessage(messages.manualTitle)"
			max-width="36rem"
			:on-hide="resetManualDownload"
		>
			<div class="flex items-start gap-3">
				<div class="grid size-10 shrink-0 place-items-center rounded-full bg-surface-4 text-orange">
					<ExternalIcon class="size-5" aria-hidden="true" />
				</div>
				<p class="m-0 leading-relaxed text-secondary">
					{{ formatMessage(messages.manualDescription) }}
				</p>
			</div>
			<template #actions>
				<div class="flex flex-wrap justify-end gap-2">
					<Button type="quiet" @click="manualModalRef?.hide()">
						{{ formatMessage(commonMessages.closeButton) }}
					</Button>
					<Button
						v-if="manualDownloadInfo?.fileUrl"
						type="colored"
						color="brand"
						@click="openManualFilePage"
					>
						<ExternalIcon class="size-4" aria-hidden="true" />
						{{ formatMessage(messages.openFilePage) }}
					</Button>
					<Button
						v-else-if="manualDownloadInfo?.modUrl"
						type="colored"
						color="brand"
						@click="openManualModPage"
					>
						<ExternalIcon class="size-4" aria-hidden="true" />
						{{ formatMessage(messages.openModPage) }}
					</Button>
				</div>
			</template>
		</NewModal>
	</template>
</template>
