<template>
  <div class="document-list-page">
    <div class="page-header">
      <h1>文档列表</h1>
      <router-link v-if="authStore.isAuthenticated" to="/documents/create" class="btn btn-primary">
        新建文档
      </router-link>
    </div>

    <div class="search-bar">
      <input v-model="keyword" type="text" placeholder="搜索文档..." @keyup.enter="handleSearch" />
      <button class="btn btn-secondary" @click="handleSearch">搜索</button>
    </div>

    <div v-if="loading" class="loading">加载中...</div>

    <div v-else-if="documents.length === 0" class="empty">暂无文档</div>

    <div v-else class="document-grid">
      <div v-for="doc in documents" :key="doc.id" class="document-card">
        <router-link :to="`/documents/${doc.id}`">
          <h3>{{ doc.title }}</h3>
          <p>{{ doc.summary || doc.content.substring(0, 100) + '...' }}</p>
          <div class="meta">
            <span>浏览: {{ doc.view_count }}</span>
            <span>{{ formatDate(doc.updated_at) }}</span>
          </div>
        </router-link>
      </div>
    </div>

    <div v-if="totalPages > 1" class="pagination">
      <button :disabled="currentPage === 1" @click="changePage(currentPage - 1)">上一页</button>
      <span>{{ currentPage }} / {{ totalPages }}</span>
      <button :disabled="currentPage === totalPages" @click="changePage(currentPage + 1)">下一页</button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { documentApi } from '@/api/document'
import { useAuthStore } from '@/stores/user'
import type { Document } from '@/types/document'

const authStore = useAuthStore()
const documents = ref<Document[]>([])
const loading = ref(false)
const keyword = ref('')
const currentPage = ref(1)
const pageSize = ref(20)
const total = ref(0)

const totalPages = computed(() => Math.ceil(total.value / pageSize.value))

const fetchDocuments = async () => {
  loading.value = true
  try {
    const response = await documentApi.list({
      page: currentPage.value,
      page_size: pageSize.value,
      keyword: keyword.value || undefined,
    })
    documents.value = response.data.items
    total.value = response.data.total
  } catch (error) {
    console.error('Failed to fetch documents:', error)
  } finally {
    loading.value = false
  }
}

const handleSearch = () => {
  currentPage.value = 1
  fetchDocuments()
}

const changePage = (page: number) => {
  currentPage.value = page
  fetchDocuments()
}

const formatDate = (date: string) => {
  return new Date(date).toLocaleDateString('zh-CN')
}

onMounted(fetchDocuments)
</script>

<style scoped>
.document-list-page {
  max-width: 1200px;
  margin: 0 auto;
  padding: 40px 20px;
}

.page-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 32px;
}

.page-header h1 {
  font-size: 28px;
  color: #333;
}

.btn {
  padding: 10px 20px;
  border-radius: 6px;
  text-decoration: none;
  font-size: 14px;
  cursor: pointer;
  border: none;
}

.btn-primary {
  background: #409eff;
  color: #fff;
}

.btn-secondary {
  background: #f5f5f5;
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
  font-size: 14px;
}

.loading, .empty {
  text-align: center;
  padding: 40px;
  color: #666;
}

.document-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
  gap: 24px;
}

.document-card {
  background: #fff;
  border-radius: 8px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
  overflow: hidden;
}

.document-card a {
  text-decoration: none;
  color: inherit;
  display: block;
  padding: 20px;
}

.document-card h3 {
  font-size: 18px;
  margin-bottom: 8px;
  color: #333;
}

.document-card p {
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

.pagination {
  display: flex;
  justify-content: center;
  align-items: center;
  gap: 16px;
  margin-top: 32px;
}

.pagination button {
  padding: 8px 16px;
  border: 1px solid #ddd;
  border-radius: 4px;
  background: #fff;
  cursor: pointer;
}

.pagination button:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
</style>