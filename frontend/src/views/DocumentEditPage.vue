<template>
  <div class="document-edit-page">
    <h1>{{ isCreate ? '新建文档' : '编辑文档' }}</h1>

    <form @submit.prevent="handleSubmit">
      <div class="form-group">
        <label>标题</label>
        <input v-model="form.title" type="text" required />
      </div>

      <div class="form-group">
        <label>内容</label>
        <textarea v-model="form.content" rows="20" required></textarea>
      </div>

      <div class="form-group">
        <label>摘要（可选）</label>
        <textarea v-model="form.summary" rows="3"></textarea>
      </div>

      <div class="form-actions">
        <button type="button" class="btn btn-secondary" @click="goBack">取消</button>
        <button type="submit" class="btn btn-primary" :disabled="loading">
          {{ loading ? '保存中...' : '保存' }}
        </button>
      </div>
    </form>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { documentApi } from '@/api/document'
import type { CreateDocumentRequest } from '@/types/document'

const route = useRoute()
const router = useRouter()

const isCreate = computed(() => route.name === 'DocumentCreate')
const loading = ref(false)

const form = ref<CreateDocumentRequest>({
  title: '',
  content: '',
  summary: '',
})

const fetchDocument = async () => {
  if (isCreate.value) return

  try {
    const response = await documentApi.get(route.params.id as string)
    form.value = {
      title: response.data.title,
      content: response.data.content,
      summary: response.data.summary,
    }
  } catch (error) {
    console.error('Failed to fetch document:', error)
  }
}

const handleSubmit = async () => {
  loading.value = true

  try {
    if (isCreate.value) {
      const response = await documentApi.create(form.value)
      router.push(`/documents/${response.data.id}`)
    } else {
      await documentApi.update(route.params.id as string, form.value)
      router.push(`/documents/${route.params.id}`)
    }
  } catch (error) {
    console.error('Failed to save document:', error)
  } finally {
    loading.value = false
  }
}

const goBack = () => {
  router.back()
}

onMounted(fetchDocument)
</script>

<style scoped>
.document-edit-page {
  max-width: 800px;
  margin: 0 auto;
  padding: 40px 20px;
}

h1 {
  margin-bottom: 32px;
  color: #333;
}

.form-group {
  margin-bottom: 24px;
}

.form-group label {
  display: block;
  margin-bottom: 8px;
  font-weight: 500;
  color: #333;
}

.form-group input,
.form-group textarea {
  width: 100%;
  padding: 12px;
  border: 1px solid #ddd;
  border-radius: 6px;
  font-size: 14px;
  font-family: inherit;
}

.form-group textarea {
  resize: vertical;
}

.form-actions {
  display: flex;
  gap: 12px;
  justify-content: flex-end;
}

.btn {
  padding: 10px 20px;
  border-radius: 6px;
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

.btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
</style>