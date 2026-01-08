import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { save, open } from '@tauri-apps/plugin-dialog'
import { Camera, Play, Square, Download, Settings, FileText } from 'lucide-react'
import {
  DndContext,
  closestCenter,
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
  DragEndEvent,
} from '@dnd-kit/core'
import {
  SortableContext,
  sortableKeyboardCoordinates,
  verticalListSortingStrategy,
} from '@dnd-kit/sortable'
import StepCard from './components/StepCard'
import SettingsPanel from './components/SettingsPanel'

interface TutorialStep {
  id: string
  order: number
  screenshot_path: string
  screenshot_base64: string | null
  description: string
  action_type: string
  click_position: [number, number] | null
  timestamp: string
}

interface Tutorial {
  id: string
  title: string
  description: string
  steps: TutorialStep[]
  created_at: string
  updated_at: string
}

interface CommandResult<T> {
  success: boolean
  data: T | null
  error: string | null
}

function App() {
  const [tutorial, setTutorial] = useState<Tutorial | null>(null)
  const [isMonitoring, setIsMonitoring] = useState(false)
  const [isCapturing, setIsCapturing] = useState(false)
  const [showSettings, setShowSettings] = useState(false)
  const [tutorialTitle, setTutorialTitle] = useState('新建教程')

  useEffect(() => {
    loadTutorial()

    // 监听自动截图事件
    const unlistenAuto = listen<TutorialStep>('auto-capture', (event) => {
      console.log('收到自动截图事件:', event.payload)
      loadTutorial()
    })

    // 监听快捷键截图事件
    const unlistenShortcut = listen<TutorialStep>('shortcut-capture', (event) => {
      console.log('收到快捷键截图事件:', event.payload)
      loadTutorial()
    })

    return () => {
      unlistenAuto.then(fn => fn())
      unlistenShortcut.then(fn => fn())
    }
  }, [])

  const loadTutorial = async () => {
    const result = await invoke<CommandResult<Tutorial>>('get_tutorial')
    if (result.success && result.data) {
      setTutorial(result.data)
      setTutorialTitle(result.data.title)
    }
  }

  const captureScreenshot = async () => {
    setIsCapturing(true)
    try {
      const result = await invoke<CommandResult<TutorialStep>>('capture_screenshot')
      if (result.success) {
        await loadTutorial()
      } else {
        console.error('截图失败:', result.error)
      }
    } finally {
      setIsCapturing(false)
    }
  }

  const toggleMonitoring = async () => {
    if (isMonitoring) {
      await invoke('stop_monitoring')
      setIsMonitoring(false)
    } else {
      await invoke('start_monitoring')
      setIsMonitoring(true)
    }
  }

  const generateAiDescription = async (stepId: string) => {
    const result = await invoke<CommandResult<string>>('generate_ai_description', { stepId })
    if (result.success) {
      await loadTutorial()
    } else {
      alert(`AI 错误: ${result.error}`)
    }
  }

  const updateDescription = async (stepId: string, description: string) => {
    await invoke('update_step_description', { stepId, description })
    await loadTutorial()
  }

  const deleteStep = async (stepId: string) => {
    await invoke('delete_step', { stepId })
    await loadTutorial()
  }

  const exportTutorial = async (format: string) => {
    const extensions: Record<string, string[]> = {
      markdown: ['md'],
      html: ['html'],
      'html-self': ['html'],
    }

    const path = await save({
      filters: [{ name: format.toUpperCase(), extensions: extensions[format] || ['txt'] }],
    })

    if (path) {
      const result = await invoke<CommandResult<string>>('export_tutorial', {
        options: { format, path },
      })
      if (result.success) {
        alert(`已导出到 ${path}`)
      } else {
        alert(`导出失败: ${result.error}`)
      }
    }
  }

  const saveTutorialFile = async () => {
    const path = await save({
      filters: [{ name: '教程文件', extensions: ['json'] }],
    })
    if (path) {
      await invoke('save_tutorial', { path })
    }
  }

  const loadTutorialFile = async () => {
    const path = await open({
      filters: [{ name: '教程文件', extensions: ['json'] }],
    })
    if (path) {
      await invoke('load_tutorial', { path: path as string })
      await loadTutorial()
    }
  }

  const sensors = useSensors(
    useSensor(PointerSensor),
    useSensor(KeyboardSensor, {
      coordinateGetter: sortableKeyboardCoordinates,
    })
  )

  const handleDragEnd = async (event: DragEndEvent) => {
    const { active, over } = event

    if (over && active.id !== over.id) {
      const activeId = active.id as string
      const overId = over.id as string

      const activeIndex = tutorial?.steps.findIndex((s) => s.id === activeId)
      const overIndex = tutorial?.steps.findIndex((s) => s.id === overId)

      if (activeIndex !== undefined && overIndex !== undefined && activeIndex !== overIndex) {
        await invoke('reorder_steps', { step_id: activeId, new_order: overIndex })
        await loadTutorial()
      }
    }
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-900 via-slate-800 to-slate-900">
      {/* 标题栏 */}
      <header className="sticky top-0 z-50 bg-slate-900/80 backdrop-blur-lg border-b border-slate-700">
        <div className="max-w-7xl mx-auto px-4 py-3">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-3">
              <div className="w-10 h-10 bg-gradient-to-br from-blue-500 to-purple-600 rounded-xl flex items-center justify-center">
                <FileText className="w-6 h-6 text-white" />
              </div>
              <div>
                <h1 className="text-xl font-bold text-white">教程工坊</h1>
                <p className="text-xs text-slate-400">截图教程生成器</p>
              </div>
            </div>

            <div className="flex items-center gap-2">
              <button
                onClick={captureScreenshot}
                disabled={isCapturing}
                className="flex items-center gap-2 px-4 py-2 bg-blue-600 hover:bg-blue-700 disabled:opacity-50 text-white rounded-lg transition-colors"
                title="快捷键: ⌘⇧S"
              >
                <Camera className="w-4 h-4" />
                {isCapturing ? '截图中...' : '截图'}
                <kbd className="hidden sm:inline-block px-1.5 py-0.5 text-xs bg-blue-700/50 rounded">⌘⇧S</kbd>
              </button>

              {/* Auto-capture disabled on macOS due to system API limitations */}
              {navigator.platform.includes('Mac') ? (
                <div
                  className="flex items-center gap-2 px-4 py-2 bg-slate-600 text-slate-400 rounded-lg cursor-not-allowed"
                  title="macOS 系统限制，请使用快捷键 ⌘⇧S 截图"
                >
                  <Play className="w-4 h-4" />
                  自动
                  <span className="text-xs">(不可用)</span>
                </div>
              ) : (
                <button
                  onClick={toggleMonitoring}
                  className={`flex items-center gap-2 px-4 py-2 rounded-lg transition-colors ${
                    isMonitoring
                      ? 'bg-red-600 hover:bg-red-700 text-white'
                      : 'bg-green-600 hover:bg-green-700 text-white'
                  }`}
                >
                  {isMonitoring ? (
                    <>
                      <Square className="w-4 h-4" />
                      停止
                    </>
                  ) : (
                    <>
                      <Play className="w-4 h-4" />
                      自动
                    </>
                  )}
                </button>
              )}

              <div className="relative group">
                <button className="flex items-center gap-2 px-4 py-2 bg-slate-700 hover:bg-slate-600 text-white rounded-lg transition-colors">
                  <Download className="w-4 h-4" />
                  导出
                </button>
                <div className="absolute right-0 mt-2 w-48 bg-slate-800 border border-slate-700 rounded-lg shadow-xl opacity-0 invisible group-hover:opacity-100 group-hover:visible transition-all">
                  <button
                    onClick={() => exportTutorial('markdown')}
                    className="w-full px-4 py-2 text-left text-white hover:bg-slate-700 rounded-t-lg"
                  >
                    Markdown (.md)
                  </button>
                  <button
                    onClick={() => exportTutorial('html')}
                    className="w-full px-4 py-2 text-left text-white hover:bg-slate-700"
                  >
                    HTML 网页
                  </button>
                  <button
                    onClick={() => exportTutorial('html-self')}
                    className="w-full px-4 py-2 text-left text-white hover:bg-slate-700 rounded-b-lg"
                  >
                    HTML (独立文件)
                  </button>
                </div>
              </div>

              <button
                onClick={() => setShowSettings(true)}
                className="p-2 bg-slate-700 hover:bg-slate-600 text-white rounded-lg transition-colors"
              >
                <Settings className="w-5 h-5" />
              </button>
            </div>
          </div>
        </div>
      </header>

      {/* 主内容区 */}
      <main className="max-w-7xl mx-auto px-4 py-6">
        {/* 教程标题 */}
        <div className="mb-6">
          <input
            type="text"
            value={tutorialTitle}
            onChange={(e) => setTutorialTitle(e.target.value)}
            className="text-3xl font-bold bg-transparent text-white border-none outline-none w-full"
            placeholder="教程标题"
          />
          <p className="text-slate-400 mt-1">
            共 {tutorial?.steps.length || 0} 个步骤 | 更新于 {tutorial?.updated_at ? new Date(tutorial.updated_at).toLocaleString('zh-CN') : '从未'}
          </p>
        </div>

        {/* 步骤列表 */}
        {tutorial?.steps.length === 0 ? (
          <div className="flex flex-col items-center justify-center py-20 text-center">
            <div className="w-20 h-20 bg-slate-800 rounded-full flex items-center justify-center mb-4">
              <Camera className="w-10 h-10 text-slate-500" />
            </div>
            <h3 className="text-xl font-semibold text-white mb-2">还没有步骤</h3>
            <p className="text-slate-400 mb-4">
              点击"截图"按钮手动截图，或启用"自动"模式在点击时自动截图
            </p>
            <button
              onClick={captureScreenshot}
              className="flex items-center gap-2 px-6 py-3 bg-blue-600 hover:bg-blue-700 text-white rounded-lg transition-colors"
            >
              <Camera className="w-5 h-5" />
              截取第一张图
            </button>
          </div>
        ) : (
          <DndContext
            sensors={sensors}
            collisionDetection={closestCenter}
            onDragEnd={handleDragEnd}
          >
            <SortableContext
              items={tutorial?.steps.map((s) => s.id) || []}
              strategy={verticalListSortingStrategy}
            >
              <div className="space-y-4">
                {tutorial?.steps.map((step, index) => (
                  <StepCard
                    key={step.id}
                    step={step}
                    index={index}
                    onUpdateDescription={(desc) => updateDescription(step.id, desc)}
                    onGenerateAi={() => generateAiDescription(step.id)}
                    onDelete={() => deleteStep(step.id)}
                  />
                ))}
              </div>
            </SortableContext>
          </DndContext>
        )}

        {/* 底部操作栏 */}
        <div className="fixed bottom-6 left-1/2 -translate-x-1/2 flex items-center gap-2 bg-slate-800/90 backdrop-blur-lg px-4 py-2 rounded-full shadow-xl border border-slate-700">
          <button
            onClick={saveTutorialFile}
            className="px-3 py-1.5 text-sm text-white hover:bg-slate-700 rounded-lg transition-colors"
          >
            保存项目
          </button>
          <span className="text-slate-600">|</span>
          <button
            onClick={loadTutorialFile}
            className="px-3 py-1.5 text-sm text-white hover:bg-slate-700 rounded-lg transition-colors"
          >
            打开项目
          </button>
        </div>
      </main>

      {/* 设置面板 */}
      {showSettings && <SettingsPanel onClose={() => setShowSettings(false)} />}
    </div>
  )
}

export default App
