<script setup lang="ts">
import { DropdownIcon, NewspaperIcon } from '@modrinth/assets'
import { ButtonLink, defineMessages, NewsArticleCard, useVIntl } from '@modrinth/ui'
import { useQuery } from '@tanstack/vue-query'
import { useLocalStorage } from '@vueuse/core'
import { watch } from 'vue'

import { newsArticlesQueryOptions } from './queries'

const { formatMessage } = useVIntl()
const messages = defineMessages({
	news: {
		id: 'app.news.title',
		defaultMessage: 'News',
	},
	viewAllNews: {
		id: 'app.news.view-all',
		defaultMessage: 'View all news',
	},
})

const collapsed = useLocalStorage('curserinth.news.collapsed', false)
const { data: news, error } = useQuery({
	...newsArticlesQueryOptions(),
	enabled: () => !collapsed.value,
	select: (articles) => articles.slice(0, 4),
})

watch(error, (error) => {
	if (error) console.error('Failed to fetch news articles', error)
})
</script>

<template>
	<div v-if="collapsed || news?.length" class="p-4">
		<h3 class="m-0 text-base font-medium text-primary">
			<button
				type="button"
				class="flex w-full items-center justify-between rounded-lg text-left hover:text-contrast"
				:aria-expanded="!collapsed"
				aria-controls="curserinth-news-feed"
				@click="collapsed = !collapsed"
			>
				{{ formatMessage(messages.news) }}
				<DropdownIcon
					class="size-5 transition-transform"
					:class="{ 'rotate-180': !collapsed }"
					aria-hidden="true"
				/>
			</button>
		</h3>
		<div
			v-show="!collapsed"
			id="curserinth-news-feed"
			class="mt-4 flex w-full flex-col items-center space-y-4"
		>
			<NewsArticleCard v-for="item in news" :key="item.path" :article="item" />
			<ButtonLink
				type="colored"
				color="brand"
				size="xl"
				href="https://modrinth.com/news"
				target="_blank"
				class="my-4"
			>
				<NewspaperIcon />
				{{ formatMessage(messages.viewAllNews) }}
			</ButtonLink>
		</div>
	</div>
</template>
