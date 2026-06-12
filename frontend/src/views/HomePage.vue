<template>
  <div class="home-page">
    <section class="hero">
      <h1>KnowFlow 知识库</h1>
      <p>记录、分享、探索知识</p>
      <div class="hero-actions">
        <router-link to="/documents" class="btn btn-primary">浏览文档</router-link>
        <router-link v-if="authStore.isAuthenticated" to="/documents/create" class="btn btn-secondary">创建文档</router-link>
      </div>
    </section>

    <section class="features">
      <div class="feature-card">
        <h3>📝 文档管理</h3>
        <p>创建、编辑、组织您的知识文档</p>
      </div>
      <div class="feature-card">
        <h3>🔍 全文搜索</h3>
        <p>快速找到您需要的知识</p>
      </div>
      <div class="feature-card">
        <h3>💬 评论互动</h3>
        <p>与他人讨论交流</p>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { useAuthStore } from '@/stores/user'

const authStore = useAuthStore()
</script>

<style scoped>
.home-page {
  max-width: 1200px;
  margin: 0 auto;
  padding: 40px 20px;
}

.hero {
  text-align: center;
  padding: 80px 0;
}

.hero h1 {
  font-size: 48px;
  margin-bottom: 16px;
  color: #333;
}

.hero p {
  font-size: 20px;
  color: #666;
  margin-bottom: 32px;
}

.hero-actions {
  display: flex;
  gap: 16px;
  justify-content: center;
}

.btn {
  padding: 12px 24px;
  border-radius: 8px;
  text-decoration: none;
  font-size: 16px;
}

.btn-primary {
  background: #409eff;
  color: #fff;
}

.btn-secondary {
  background: #f5f5f5;
  color: #333;
}

.features {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 32px;
  margin-top: 60px;
}

.feature-card {
  background: #fff;
  padding: 32px;
  border-radius: 12px;
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.1);
  text-align: center;
}

.feature-card h3 {
  font-size: 20px;
  margin-bottom: 12px;
}

.feature-card p {
  color: #666;
}
</style>