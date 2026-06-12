<template>
  <div class="document-detail-page">
    <div v-if="loading" class="loading">加载中...</div>

    <div v-else-if="document" class="document-content">
      <div class="document-header">
        <h1>{{ document.title }}</h1>
        <div class="meta">
          <span>浏览: {{ document.view_count }}</span>
          <span>版本: {{ document.version }}</span>
          <span>{{ formatDate(document.updated_at) }}</span>
        </div>
      </div>

      <div class="document-body" v-html="renderedContent"></div>

      <div class="document-actions" v-if="authStore.isAuthenticated && authStore.user?.id === document.author_id">
        <router-link :to="`/documents/${document.id}/edit`" class="btn btn-secondary">编辑</router-link>
        <button class="btn btn-danger" @click="handleDelete">删除</button>
      </div>

      <CommentSection :document-id="document.id" />
    </div>

    <div v-else class="empty">文档不存在</div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { documentApi } from '@/api/document'
import { useAuthStore } from '@/stores/user'
import CommentSection from '@/components/comment/CommentSection.vue'
import type { Document } from '@/types/document'

const route = useRoute()
const router = useRouter()
const authStore = useAuthStore()

const document = ref<Document | null>(null)
const loading = ref(false)

const renderedContent = computed(() => {
  if (!document.value) return ''
  // Simple markdown rendering - in real app, use a proper library
  return document.value.content
    .replace(/\n/g, '<br>')
    .replace(/\*\*(.*?)\*\*/g, '<strong>$1</strong>')
    .replace(/\*(.*?)\*/g, '<em>$1</em>')
})

const fetchDocument = async () => {
  loading.value = true
  try {
    const response = await documentApi.get(route.params.id as string)
    document.value = response.data
  } catch (error) {
    console.error('Failed to fetch document:', error)
  } finally {
    loading.value = false
  }
}

const handleDelete = async () => {
  if (!confirm('确定要删除这篇文档吗？')) return

  try {
    await documentApi.delete(route.params.id as string)
    router.push('/documents')
  } catch (error) {
    console.error('Failed to delete document:', error)
  }
}

const formatDate = (date: string) => {
  return new Date(date).toLocaleDateString('zh-CN')
}

onMounted(fetchDocument)
</script>

<style scoped>
.document-detail-page {
  max-width: 800px;
  margin: 0 auto;
  padding: 40px 20px;
}

.loading, .empty {
  text-align: center;
  padding: 40px;
  color: #666;
}

.document-header {
  margin-bottom: 32px;
  padding-bottom: 20px;
  border-bottom: 1px solid #eee;
}

.document-header h1 {
  font-size: 32px;
  color: #333;
  margin-bottom: 12px;
}

.meta {
  display: flex;
  gap: 16px;
  font-size: 14px;
  color: #666;
}

.document-body {
  line-height: 1.8;
  font-size: 16px;
  color: #333;
}

.document-actions {
  margin-top: 32px;
  padding-top: 20px;
  border-top: 1px solid #eee;
  display: flex;
  gap: 12px;
}

.btn {
  padding: 10px 20px;
  border-radius: 6px;
  text-decoration: none;
  font-size: 14px;
  cursor: pointer;
  border: none;
}

.btn-secondary {
  background: #f5f5f5;
  color: #333;
}

.btn-danger {
  background: #f56c6c;
  color: #fff;
}
</style>