<template>
  <div class="search-page">
    <h1>搜索</h1>

    <div class="search-bar">
      <input v-model="keyword" type="text" placeholder="输入关键词搜索..." @keyup.enter="handleSearch" />
      <button class="btn btn-primary" @click="handleSearch">搜索</button>
    </div>

    <div v-if="loading" class="loading">搜索中...</div>

    <div v-else-if="results.length > 0" class="search-results">
      <div v-for="doc in results" :key="doc.id" class="result-item">
        <router-link :to="`/documents/${doc.id}`">
          <h3>{{ doc.title }}</h3>
          <p>{{ doc.summary || doc.content.substring(0, 150) + '...' }}</p>
          <div class="meta">
            <span>浏览: {{ doc.view_count }}</span>
            <span>{{ formatDate(doc.updated_at) }}</span>
          </div>
        </router-link>
      </div>
    </div>

    <div v-else-if="searched" class="empty">未找到相关文档</div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { documentApi } from '@/api/document'
import type { Document } from '@/types/document'

const keyword = ref('')
const results = ref<Document[]>([])
const loading = ref(false)
const searched = ref(false)

const handleSearch = async () => {
  if (!keyword.value.trim()) return

  loading.value = true
  searched.value = true

  try {
    const response = await documentApi.list({ keyword: keyword.value })
    results.value = response.data.items
  } catch (error) {
    console.error('Search failed:', error)
  } finally {
    loading.value = false
  }
}

const formatDate = (date: string) => {
  return new Date(date).toLocaleDateString('zh-CN')
}
</script>

<style scoped>
.search-page {
  max-width: 800px;
  margin: 0 auto;
  padding: 40px 20px;
}

h1 {
  margin-bottom: 32px;
  color: #333;
}

.search-bar {
  display: flex;
  gap: 12px;
  margin-bottom: 32px;
}

.search-bar input {
  flex: 1;
  padding: 12px;
  border: 1px solid #ddd;
  border-radius: 6px;
  font-size: 16px;
}

.btn {
  padding: 12px 24px;
  border-radius: 6px;
  font-size: 16px;
  cursor: pointer;
  border: none;
}

.btn-primary {
  background: #409eff;
  color: #fff;
}

.loading, .empty {
  text-align: center;
  padding: 40px;
  color: #666;
}

.search-results {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.result-item {
  background: #fff;
  border-radius: 8px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
  overflow: hidden;
}

.result-item a {
  text-decoration: none;
  color: inherit;
  display: block;
  padding: 20px;
}

.result-item h3 {
  font-size: 18px;
  margin-bottom: 8px;
  color: #333;
}

.result-item p {
  color: #666;
  font-size: 14px;
  margin-bottom: 12px;
  line-height: 1.5;
}

.meta {
  display: flex;
  justify-content: space-between;
  font-size: 12px;
  color: #999;
}
</style>