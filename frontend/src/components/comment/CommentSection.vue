<template>
  <div class="comment-section">
    <h3>评论 ({{ total }})</h3>

    <div v-if="authStore.isAuthenticated" class="comment-form">
      <textarea v-model="newComment" placeholder="写下你的评论..." rows="4"></textarea>
      <button class="btn btn-primary" @click="submitComment" :disabled="!newComment.trim()">发表评论</button>
    </div>
    <div v-else class="login-prompt">
      <router-link to="/login">登录</router-link> 后发表评论
    </div>

    <div class="comment-list">
      <div v-for="comment in comments" :key="comment.id" class="comment-item">
        <div class="comment-header">
          <span class="user-id">{{ comment.user_id.substring(0, 8) }}...</span>
          <span class="time">{{ formatDate(comment.created_at) }}</span>
        </div>
        <div class="comment-content">{{ comment.content }}</div>
        <div class="comment-actions">
          <button class="like-btn" @click="handleLike(comment.id)">
            👍 {{ comment.likes }}
          </button>
          <button v-if="authStore.user?.id === comment.user_id" class="delete-btn" @click="handleDelete(comment.id)">
            删除
          </button>
        </div>
      </div>
    </div>

    <div v-if="comments.length === 0" class="empty">暂无评论</div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { commentApi } from '@/api/comment'
import { useAuthStore } from '@/stores/user'
import type { Comment } from '@/types/comment'

const props = defineProps<{
  documentId: string
}>()

const authStore = useAuthStore()
const comments = ref<Comment[]>([])
const newComment = ref('')
const total = ref(0)

const fetchComments = async () => {
  try {
    const response = await commentApi.list(props.documentId)
    comments.value = response.data.items
    total.value = response.data.total
  } catch (error) {
    console.error('Failed to fetch comments:', error)
  }
}

const submitComment = async () => {
  if (!newComment.value.trim()) return

  try {
    await commentApi.create({
      document_id: props.documentId,
      content: newComment.value,
    })
    newComment.value = ''
    fetchComments()
  } catch (error) {
    console.error('Failed to submit comment:', error)
  }
}

const handleLike = async (id: string) => {
  try {
    await commentApi.like(id)
    fetchComments()
  } catch (error) {
    console.error('Failed to like comment:', error)
  }
}

const handleDelete = async (id: string) => {
  if (!confirm('确定要删除这条评论吗？')) return

  try {
    await commentApi.delete(id)
    fetchComments()
  } catch (error) {
    console.error('Failed to delete comment:', error)
  }
}

const formatDate = (date: string) => {
  return new Date(date).toLocaleString('zh-CN')
}

onMounted(fetchComments)
</script>

<style scoped>
.comment-section {
  margin-top: 40px;
  padding-top: 20px;
  border-top: 1px solid #eee;
}

.comment-section h3 {
  font-size: 20px;
  margin-bottom: 20px;
}

.comment-form {
  margin-bottom: 32px;
}

.comment-form textarea {
  width: 100%;
  padding: 12px;
  border: 1px solid #ddd;
  border-radius: 6px;
  resize: vertical;
  font-size: 14px;
  margin-bottom: 12px;
}

.login-prompt {
  padding: 20px;
  background: #f5f5f5;
  border-radius: 6px;
  text-align: center;
  margin-bottom: 32px;
}

.login-prompt a {
  color: #409eff;
}

.comment-list {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.comment-item {
  background: #fff;
  padding: 16px;
  border-radius: 8px;
  box-shadow: 0 1px 4px rgba(0, 0, 0, 0.1);
}

.comment-header {
  display: flex;
  justify-content: space-between;
  margin-bottom: 8px;
}

.user-id {
  font-weight: 500;
  color: #333;
}

.time {
  font-size: 12px;
  color: #999;
}

.comment-content {
  color: #333;
  line-height: 1.6;
}

.comment-actions {
  margin-top: 12px;
  display: flex;
  gap: 12px;
}

.like-btn, .delete-btn {
  background: none;
  border: none;
  font-size: 14px;
  cursor: pointer;
  color: #666;
}

.like-btn:hover {
  color: #409eff;
}

.delete-btn:hover {
  color: #f56c6c;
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

.btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.empty {
  text-align: center;
  padding: 20px;
  color: #666;
}
</style>