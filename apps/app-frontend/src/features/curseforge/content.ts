import type { Labrinth } from '@modrinth/api-client'

import { getCurseForgeModFiles } from '@/platform/app-lib/curseforge/commands'
import type { CurseForgeModLoader } from '@/platform/app-lib/curseforge/types'

export function isCurseForgeId(id?: string | null) {
	return !!id && /^cf:[0-9]+$/.test(id)
}

// CurseForge uses a free-form display name. Keep release qualifiers when shortening it.
export function curseForgeVersionLabel(name: string, gameVersion: string) {
	const label = name.trim().replace(/\.(jar|zip)$/i, '')
	const suffix = label.match(/(?:^|\s+-\s+|\s+)(v?\d+(?:\.\d+)+(?:[-+._][\w.+-]+)?)$/i)?.[1]
	if (suffix && suffix !== gameVersion) return suffix
	return label
}

const loaders: Record<string, CurseForgeModLoader> = { forge: 1, fabric: 4, quilt: 5, neoforge: 6 }

export async function getCurseForgeVersions(
	projectId: string,
	gameVersion: string,
	loader: string,
	type: string,
) {
	const versions: Labrinth.Versions.v2.Version[] = []
	const pageSize = 50
	for (let index = 0; index < 10000; index += pageSize) {
		const page = await getCurseForgeModFiles(Number(projectId.slice(3)), {
			gameVersion,
			modLoaderType: type === 'mod' ? loaders[loader] : undefined,
			index,
			pageSize,
		})
		for (const file of page.data) {
			if (file.isAvailable === false || file.isServerPack) continue
			const name = file.displayName.trim() || file.fileName
			versions.push({
				id: 'cf:' + file.id,
				project_id: projectId,
				author_id: '',
				name,
				version_number: curseForgeVersionLabel(name, gameVersion),
				changelog: '',
				game_versions: [gameVersion],
				loaders: [type === 'mod' ? loader : type],
				featured: false,
				status: 'listed',
				version_type:
					file.releaseType === 1 ? 'release' : file.releaseType === 2 ? 'beta' : 'alpha',
				downloads: file.downloadCount,
				date_published: file.fileDate ?? '',
				files: [],
				dependencies: [],
			})
		}
		if (page.data.length < pageSize || index + pageSize >= page.pagination.totalCount) break
	}
	return versions.sort((a, b) => b.date_published.localeCompare(a.date_published))
}
