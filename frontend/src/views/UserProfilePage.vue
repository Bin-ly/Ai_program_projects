<template>
  <div class="profile-page">
    <h1>个人中心</h1>

    <div v-if="authStore.user" class="profile-card">
      <div class="avatar">
        <img v-if="authStore.user.avatar_url" :src="authStore.user.avatar_url" alt="avatar" />
        <div v-else class="avatar-placeholder">{{ authStore.user.username.charAt(0).toUpperCase() }}</div>
      </div>

      <div class="profile-info">
        <div class="info-item">
          <label>用户名</label>
          <span>{{ authStore.user.username }}</span>
        </div>
        <div class="info-item">
          <label>邮箱</label>
          <span>{{ authStore.user.email }}</span>
        </div>
        <div class="info-item">
          <label>显示名称</label>
          <span>{{ authStore.user.display_name || '未设置' }}</span>
        </div>
        <div class="info-item">
          <label>角色</label>
          <span>{{ authStore.user.role === 'admin' ? '管理员' : '普通用户' }}</span>
        </div>
        <div class="info-item">
          <label>注册时间</label>
          <span>{{ formatDate(authStore.user.created_at) }}</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'
import { useAuthStore } from '@/stores/user'

const authStore = useAuthStore()

onMounted(() => {
  authStore.fetchUser()
})

const formatDate = (date: string) => {
  return new Date(date).toLocaleDateString('zh-CN')
}
</script>

<style scoped>
.profile-page {
  max-width: 600px;
  margin: 0 auto;
  padding: 40px 20px;
}

h1 {
  margin-bottom: 32px;
  color: #333;
}

.profile-card {
  background: #fff;
  border-radius: 12px;
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.1);
  padding: 32px;
}

.avatar {
  text-align: center;
  margin-bottom: 24px;
}

.avatar img {
  width: 100px;
  height: 100px;
  border-radius: 50%;
  object-fit: cover;
}

.avatar-placeholder {
  width: 100px;
  height: 100px;
  border-radius: 50%;
  background: #409eff;
  color: #fff;
  font-size: 36px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.profile-info {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.info-item {
  display: flex;
  justify-content: space-between;
  padding: 12px 0;
  border-bottom: 1px solid #eee;
}

.info-item label {
  color: #666;
}

.info-item span {
  color: #333;
}
</style>