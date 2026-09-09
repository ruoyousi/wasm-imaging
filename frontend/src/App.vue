<script setup lang="ts">
import ImageProcessor from './components/ImageProcessor.vue'
</script>

<template>
  <div class="min-h-screen bg-gray-900">
    <header class="bg-gray-800 shadow-sm">
      <div class="max-w-7xl mx-auto px-4 py-4 sm:px-6 lg:px-8 flex items-center gap-3">
        <svg class="w-12 h-12" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="url(#header-gradient)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <defs>
            <linearGradient id="header-gradient" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" style="stop-color:#3b82f6"/>
              <stop offset="100%" style="stop-color:#ec4899"/>
            </linearGradient>
          </defs>
          <rect x="3" y="3" width="18" height="18" rx="2" ry="2"/>
          <circle cx="8.5" cy="8.5" r="1.5"/>
          <path d="M21 15l-5-5L5 21"/>
        </svg>
        <div>
          <h1 class="text-2xl font-bold text-white">快图</h1>
          <p class="text-sm text-gray-400">免费在线图片处理工具</p>
        </div>
      </div>
    </header>
    <main class="max-w-7xl mx-auto px-4 py-8 sm:px-6 lg:px-8">
      <ImageProcessor />
    </main>
    <footer class="text-center text-gray-500 text-sm py-4">
      所有操作都在本地浏览器中进行，不上传图片到云端，不收集任何资料。
    </footer>
  </div>
</template>
