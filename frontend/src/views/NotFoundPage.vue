<template>
  <div class="not-found-page">
    <h1>404</h1>
    <p>页面不存在</p>
    <router-link to="/" class="btn btn-primary">返回首页</router-link>
  </div>
</template>

<style scoped>
.not-found-page {
  text-align: center;
  padding: 100px 20px;
}

h1 {
  font-size: 72px;
  color: #333;
  margin-bottom: 16px;
}

p {
  font-size: 20px;
  color: #666;
  margin-bottom: 32px;
}

.btn {
  padding: 12px 24px;
  border-radius: 6px;
  text-decoration: none;
  font-size: 16px;
}

.btn-primary {
  background: #409eff;
  color: #fff;
}
</style>