<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { Cropper } from 'vue-advanced-cropper'
import 'vue-advanced-cropper/dist/style.css'
import init, { grayscale, crop, rotate_left, rotate_right, flip_horizontal, flip_vertical } from '@/wasm/wasm_imaging.js'

const canvasRef = ref<HTMLCanvasElement | null>(null)
const cropperRef = ref<InstanceType<typeof Cropper> | null>(null)
const originalImageData = ref<ImageData | null>(null)
const initialImageData = ref<ImageData | null>(null)
const imageSize = ref({ width: 0, height: 0 })
const isWasmReady = ref(false)
const showCropper = ref(false)
const cropperImageUrl = ref('')

onMounted(async () => {
  try {
    await init()
    isWasmReady.value = true
  } catch (error) {
    console.error('Failed to initialize WASM:', error)
  }
})

const handleImageUpload = (event: Event) => {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return

  const img = new Image()
  img.onload = () => {
    const canvas = canvasRef.value
    if (!canvas) return

    canvas.width = img.width
    canvas.height = img.height
    const ctx = canvas.getContext('2d')
    if (!ctx) return

    ctx.drawImage(img, 0, 0)
    originalImageData.value = ctx.getImageData(0, 0, canvas.width, canvas.height)
    initialImageData.value = ctx.getImageData(0, 0, canvas.width, canvas.height)
    imageSize.value = { width: canvas.width, height: canvas.height }
  }
  img.src = URL.createObjectURL(file)
}

const handleGrayscale = () => {
  const canvas = canvasRef.value
  if (!canvas || !originalImageData.value) return

  const ctx = canvas.getContext('2d')
  if (!ctx) return

  const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height)
  const data = new Uint8Array(imageData.data.buffer)

  grayscale(data, canvas.width, canvas.height)

  const newImageData = new ImageData(new Uint8ClampedArray(data), canvas.width, canvas.height)
  ctx.putImageData(newImageData, 0, 0)
}

const handleReset = () => {
  const canvas = canvasRef.value
  if (!canvas || !initialImageData.value) return

  const ctx = canvas.getContext('2d')
  if (!ctx) return

  canvas.width = initialImageData.value.width
  canvas.height = initialImageData.value.height
  ctx.putImageData(initialImageData.value, 0, 0)
  originalImageData.value = initialImageData.value
  imageSize.value = { width: canvas.width, height: canvas.height }
}

const startCrop = () => {
  const canvas = canvasRef.value
  if (!canvas) return

  cropperImageUrl.value = canvas.toDataURL('image/png')
  showCropper.value = true
}

const confirmCrop = () => {
  const cropper = cropperRef.value
  if (!cropper) return

  const canvas = cropper.getResult().canvas
  if (!canvas) return

  const mainCanvas = canvasRef.value
  if (!mainCanvas) return

  const ctx = mainCanvas.getContext('2d')
  if (!ctx) return

  mainCanvas.width = canvas.width
  mainCanvas.height = canvas.height
  ctx.drawImage(canvas, 0, 0)

  originalImageData.value = ctx.getImageData(0, 0, mainCanvas.width, mainCanvas.height)
  imageSize.value = { width: mainCanvas.width, height: mainCanvas.height }
  showCropper.value = false
}

const handleCropCancel = () => {
  showCropper.value = false
}

const downloadImage = () => {
  const canvas = canvasRef.value
  if (!canvas) return

  const link = document.createElement('a')
  link.download = 'processed-image.png'
  link.href = canvas.toDataURL('image/png')
  link.click()
}

const handleRotateLeft = () => {
  const canvas = canvasRef.value
  if (!canvas || !originalImageData.value) return

  const ctx = canvas.getContext('2d')
  if (!ctx) return

  const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height)
  const data = new Uint8Array(imageData.data.buffer)

  const rotatedData = rotate_left(data, canvas.width, canvas.height)

  const newWidth = canvas.height
  const newHeight = canvas.width
  canvas.width = newWidth
  canvas.height = newHeight

  const newImageData = new ImageData(new Uint8ClampedArray(rotatedData), canvas.width, canvas.height)
  ctx.putImageData(newImageData, 0, 0)

  originalImageData.value = ctx.getImageData(0, 0, canvas.width, canvas.height)
  imageSize.value = { width: canvas.width, height: canvas.height }
}

const handleRotateRight = () => {
  const canvas = canvasRef.value
  if (!canvas || !originalImageData.value) return

  const ctx = canvas.getContext('2d')
  if (!ctx) return

  const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height)
  const data = new Uint8Array(imageData.data.buffer)

  const rotatedData = rotate_right(data, canvas.width, canvas.height)

  const newWidth = canvas.height
  const newHeight = canvas.width
  canvas.width = newWidth
  canvas.height = newHeight

  const newImageData = new ImageData(new Uint8ClampedArray(rotatedData), canvas.width, canvas.height)
  ctx.putImageData(newImageData, 0, 0)

  originalImageData.value = ctx.getImageData(0, 0, canvas.width, canvas.height)
  imageSize.value = { width: canvas.width, height: canvas.height }
}

const handleFlipHorizontal = () => {
  const canvas = canvasRef.value
  if (!canvas || !originalImageData.value) return

  const ctx = canvas.getContext('2d')
  if (!ctx) return

  const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height)
  const data = new Uint8Array(imageData.data.buffer)

  flip_horizontal(data, canvas.width, canvas.height)

  const newImageData = new ImageData(new Uint8ClampedArray(data), canvas.width, canvas.height)
  ctx.putImageData(newImageData, 0, 0)

  originalImageData.value = ctx.getImageData(0, 0, canvas.width, canvas.height)
}

const handleFlipVertical = () => {
  const canvas = canvasRef.value
  if (!canvas || !originalImageData.value) return

  const ctx = canvas.getContext('2d')
  if (!ctx) return

  const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height)
  const data = new Uint8Array(imageData.data.buffer)

  flip_vertical(data, canvas.width, canvas.height)

  const newImageData = new ImageData(new Uint8ClampedArray(data), canvas.width, canvas.height)
  ctx.putImageData(newImageData, 0, 0)

  originalImageData.value = ctx.getImageData(0, 0, canvas.width, canvas.height)
}
</script>

<template>
  <div class="space-y-6">
    <div class="bg-gray-800 rounded-lg shadow p-6">
      <div class="flex flex-wrap items-center gap-4 mb-6">
        <div class="flex flex-wrap gap-4">
          <label class="relative cursor-pointer bg-blue-500 hover:bg-blue-600 text-white font-medium py-2 px-4 rounded-lg transition-colors">
            上传图片
            <input type="file" accept="image/*" class="absolute inset-0 w-full h-full opacity-0 cursor-pointer" @change="handleImageUpload" />
          </label>

          <button
            :disabled="!isWasmReady || !originalImageData"
            class="bg-gray-500 hover:bg-gray-600 disabled:bg-gray-300 text-white font-medium py-2 px-4 rounded-lg transition-colors"
            @click="handleGrayscale"
          >
            灰度转换
          </button>

          <button
            :disabled="!isWasmReady || !originalImageData"
            class="bg-green-500 hover:bg-green-600 disabled:bg-gray-300 text-white font-medium py-2 px-4 rounded-lg transition-colors"
            @click="startCrop"
          >
            裁剪
          </button>

          <div class="flex rounded-lg overflow-hidden border border-gray-600">
            <button
              :disabled="!originalImageData"
              class="bg-indigo-500 hover:bg-indigo-600 disabled:bg-gray-300 text-white font-medium py-2 px-3 transition-colors text-sm border-r border-gray-600"
              @click="handleFlipHorizontal"
            >
              水平翻转
            </button>

            <button
              :disabled="!originalImageData"
              class="bg-indigo-500 hover:bg-indigo-600 disabled:bg-gray-300 text-white font-medium py-2 px-3 transition-colors text-sm border-r border-gray-600"
              @click="handleFlipVertical"
            >
              垂直翻转
            </button>

            <button
              :disabled="!originalImageData"
              class="bg-indigo-500 hover:bg-indigo-600 disabled:bg-gray-300 text-white font-medium py-2 px-3 transition-colors text-sm border-r border-gray-600"
              @click="handleRotateLeft"
            >
              向左90°
            </button>

            <button
              :disabled="!originalImageData"
              class="bg-indigo-500 hover:bg-indigo-600 disabled:bg-gray-300 text-white font-medium py-2 px-3 transition-colors text-sm"
              @click="handleRotateRight"
            >
              向右90°
            </button>
          </div>

          <button
            :disabled="!originalImageData"
            class="bg-yellow-500 hover:bg-yellow-600 disabled:bg-gray-300 text-white font-medium py-2 px-4 rounded-lg transition-colors"
            @click="handleReset"
          >
            重置
          </button>

          <button
            :disabled="!originalImageData"
            class="bg-purple-500 hover:bg-purple-600 disabled:bg-gray-300 text-white font-medium py-2 px-4 rounded-lg transition-colors"
            @click="downloadImage"
          >
            下载
          </button>
        </div>

        <div v-if="imageSize.width > 0" class="ml-auto text-gray-400">
          {{ imageSize.width }} x {{ imageSize.height }} <span class="text-[0.65em]">像素</span>
        </div>
      </div>

      <div class="border-2 border-dashed border-gray-600 rounded-lg p-4 flex justify-center items-center min-h-[400px] bg-gray-900">
        <canvas
          ref="canvasRef"
          class="max-w-full max-h-[600px] object-contain"
        />
      </div>

      <div v-if="!originalImageData" class="text-center text-gray-400 mt-4">
        请上传一张图片开始处理
      </div>
    </div>

    <Teleport to="body">
      <div v-if="showCropper" class="fixed inset-0 z-50 flex items-center justify-center bg-black/70">
        <div class="bg-gray-800 rounded-lg p-6 max-w-4xl w-full mx-4 max-h-[90vh] flex flex-col">
          <div class="flex justify-between items-center mb-4">
            <h3 class="text-lg font-semibold text-white">裁剪图片</h3>
            <button @click="handleCropCancel" class="text-gray-400 hover:text-white">
              <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
              </svg>
            </button>
          </div>
          <div class="flex-1 overflow-hidden rounded-lg bg-gray-900" style="height: 500px;">
            <Cropper
              ref="cropperRef"
              :src="cropperImageUrl"
              class="cropper"
            />
          </div>
          <div class="flex justify-end gap-3 mt-4">
            <button
              @click="handleCropCancel"
              class="px-4 py-2 bg-gray-600 hover:bg-gray-500 text-white rounded-lg transition-colors"
            >
              取消
            </button>
            <button
              @click="confirmCrop"
              class="px-4 py-2 bg-green-500 hover:bg-green-600 text-white rounded-lg transition-colors"
            >
              确认裁剪
            </button>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.cropper {
  height: 100%;
}
</style>
