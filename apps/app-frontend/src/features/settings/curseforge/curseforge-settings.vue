<script setup lang="ts">
import { EyeIcon, EyeOffIcon, KeyIcon, SpinnerIcon } from '@modrinth/assets'
import {
	Button,
	commonMessages,
	defineMessages,
	injectNotificationManager,
	Input,
	useVIntl,
} from '@modrinth/ui'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, ref } from 'vue'

import { curseForgeApiKeyQueryOptions, curseForgeKeys } from '@/features/curseforge/queries'
import {
	getCurseForgeErrorMessage,
	setCurseForgeApiKey,
} from '@/platform/app-lib/curseforge/commands'

const { formatMessage } = useVIntl()
const { addNotification, handleError } = injectNotificationManager()
const queryClient = useQueryClient()

const messages = defineMessages({
	title: {
		id: 'app.settings.curseforge.title',
		defaultMessage: 'CurseForge API',
	},
	description: {
		id: 'app.settings.curseforge.description',
		defaultMessage:
			'CurseForge lets you browse and install mods from its catalog. Enter your own API key to use the catalog. The CURSEFORGE_API_KEY environment variable can also provide the default key.',
	},
	apiKeyTitle: {
		id: 'app.settings.curseforge.api-key.title',
		defaultMessage: 'API key',
	},
	apiKeyDescription: {
		id: 'app.settings.curseforge.api-key.description',
		defaultMessage:
			'Your key is stored in the launcher settings. Leave this field empty if you only want to use the environment-provided key.',
	},
	apiKeyLabel: {
		id: 'app.settings.curseforge.api-key.label',
		defaultMessage: 'CurseForge API key',
	},
	apiKeyPlaceholder: {
		id: 'app.settings.curseforge.api-key.placeholder',
		defaultMessage: 'Enter your CurseForge API key',
	},
	showKey: {
		id: 'app.settings.curseforge.api-key.show',
		defaultMessage: 'Show API key',
	},
	hideKey: {
		id: 'app.settings.curseforge.api-key.hide',
		defaultMessage: 'Hide API key',
	},
	save: {
		id: 'app.settings.curseforge.api-key.save',
		defaultMessage: 'Save key',
	},
	clear: {
		id: 'app.settings.curseforge.api-key.clear',
		defaultMessage: 'Clear key',
	},
	saved: {
		id: 'app.settings.curseforge.api-key.saved',
		defaultMessage: 'CurseForge API key saved.',
	},
	cleared: {
		id: 'app.settings.curseforge.api-key.cleared',
		defaultMessage: 'Custom CurseForge API key cleared.',
	},
})

const apiKey = ref('')
const showKey = ref(false)
const apiKeyQuery = useQuery(curseForgeApiKeyQueryOptions())
const loading = computed(() => apiKeyQuery.isPending.value)
const loadError = computed(() =>
	apiKeyQuery.isError.value ? getCurseForgeErrorMessage(apiKeyQuery.error.value) : '',
)

const apiKeyMutation = useMutation({
	networkMode: 'always',
	gcTime: 0,
	mutationFn: (key: string | null) => setCurseForgeApiKey(key),
	onSuccess: async (_data, key) => {
		apiKey.value = ''
		showKey.value = false
		addNotification({
			type: 'success',
			title: formatMessage(key === null ? messages.cleared : messages.saved),
		})
		await queryClient.invalidateQueries({ queryKey: curseForgeKeys.all })
	},
	onError: (error) => handleError(new Error(getCurseForgeErrorMessage(error))),
})
const saving = computed(() => apiKeyMutation.isPending.value)

async function saveApiKey() {
	const key = apiKey.value.trim()
	if (!key || saving.value) return
	await apiKeyMutation.mutateAsync(key).catch(() => {})
}

async function clearApiKey() {
	if (saving.value) return
	await apiKeyMutation.mutateAsync(null).catch(() => {})
}
</script>

<template>
	<section class="flex max-w-3xl flex-col gap-4">
		<div class="flex items-start gap-3">
			<KeyIcon class="mt-0.5 size-6 shrink-0 text-secondary" aria-hidden="true" />
			<div>
				<h2 class="m-0 text-lg font-semibold text-contrast">
					{{ formatMessage(messages.title) }}
				</h2>
				<p class="m-0 mt-1 leading-tight">{{ formatMessage(messages.description) }}</p>
			</div>
		</div>

		<div class="flex flex-col gap-2">
			<label for="curseforge-api-key" class="font-semibold text-contrast">
				{{ formatMessage(messages.apiKeyTitle) }}
			</label>
			<p id="curseforge-api-key-description" class="m-0 leading-tight">
				{{ formatMessage(messages.apiKeyDescription) }}
			</p>

			<div v-if="loading" class="flex items-center gap-2 py-2 text-secondary">
				<SpinnerIcon class="size-5 animate-spin" aria-hidden="true" />
				{{ formatMessage(commonMessages.loadingLabel) }}
			</div>
			<template v-else>
				<Input
					id="curseforge-api-key"
					v-model="apiKey"
					:type="showKey ? 'text' : 'password'"
					:aria-label="formatMessage(messages.apiKeyLabel)"
					aria-describedby="curseforge-api-key-description"
					:placeholder="
						apiKeyQuery.data.value ? '••••••••••••' : formatMessage(messages.apiKeyPlaceholder)
					"
					:icon="KeyIcon"
					:disabled="saving"
					:error="!!loadError"
					autocomplete="off"
					spellcheck="false"
					wrapper-class="w-full max-w-xl font-mono"
					@keydown.enter.prevent="saveApiKey"
				>
					<template #trailing>
						<Button
							type="quiet"
							size="sm"
							:disabled="saving"
							:aria-label="formatMessage(showKey ? messages.hideKey : messages.showKey)"
							:title="formatMessage(showKey ? messages.hideKey : messages.showKey)"
							@click="showKey = !showKey"
						>
							<EyeOffIcon v-if="showKey" class="size-5" aria-hidden="true" />
							<EyeIcon v-else class="size-5" aria-hidden="true" />
						</Button>
					</template>
				</Input>
				<p v-if="loadError" class="m-0 text-sm text-red" role="alert">{{ loadError }}</p>
				<div class="mt-2 flex flex-wrap gap-2">
					<Button
						type="colored"
						color="brand"
						:disabled="saving || !apiKey.trim()"
						@click="saveApiKey"
					>
						{{ formatMessage(messages.save) }}
					</Button>
					<Button type="outlined" color="red" :disabled="saving" @click="clearApiKey">
						{{ formatMessage(messages.clear) }}
					</Button>
				</div>
			</template>
		</div>
	</section>
</template>
