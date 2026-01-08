import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { X, Save } from 'lucide-react'

interface AiConfig {
  provider: string
  api_key: string | null
  endpoint: string
  model: string
}

interface AppSettings {
  capture_hotkey: string
  auto_capture_enabled: boolean
  auto_capture_on_click: boolean
  auto_capture_on_key: boolean
  ai_config: AiConfig
  output_directory: string
}

interface CommandResult<T> {
  success: boolean
  data: T | null
  error: string | null
}

interface SettingsPanelProps {
  onClose: () => void
}

export default function SettingsPanel({ onClose }: SettingsPanelProps) {
  const [settings, setSettings] = useState<AppSettings | null>(null)
  const [isSaving, setIsSaving] = useState(false)

  useEffect(() => {
    loadSettings()
  }, [])

  const loadSettings = async () => {
    const result = await invoke<CommandResult<AppSettings>>('get_settings')
    if (result.success && result.data) {
      setSettings(result.data)
    }
  }

  const saveSettings = async () => {
    if (!settings) return
    setIsSaving(true)
    try {
      await invoke('save_settings', { newSettings: settings })
      onClose()
    } finally {
      setIsSaving(false)
    }
  }

  if (!settings) {
    return null
  }

  return (
    <div className="fixed inset-0 bg-black/50 backdrop-blur-sm flex items-center justify-center z-50">
      <div className="bg-slate-800 border border-slate-700 rounded-xl w-full max-w-lg max-h-[90vh] overflow-y-auto">
        {/* 标题栏 */}
        <div className="flex items-center justify-between p-4 border-b border-slate-700">
          <h2 className="text-xl font-bold text-white">设置</h2>
          <button
            onClick={onClose}
            className="p-1.5 text-slate-400 hover:bg-slate-700 rounded-lg transition-colors"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* 内容 */}
        <div className="p-4 space-y-6">
          {/* 截图设置 */}
          <section>
            <h3 className="text-lg font-semibold text-white mb-3">截图设置</h3>
            <div className="space-y-3">
              <div className="flex items-center justify-between">
                <label className="text-slate-300">点击时自动截图</label>
                <input
                  type="checkbox"
                  checked={settings.auto_capture_on_click}
                  onChange={(e) =>
                    setSettings({ ...settings, auto_capture_on_click: e.target.checked })
                  }
                  className="w-5 h-5 rounded bg-slate-700 border-slate-600 text-blue-600 focus:ring-blue-500"
                />
              </div>
              <div className="flex items-center justify-between">
                <label className="text-slate-300">按键时自动截图</label>
                <input
                  type="checkbox"
                  checked={settings.auto_capture_on_key}
                  onChange={(e) =>
                    setSettings({ ...settings, auto_capture_on_key: e.target.checked })
                  }
                  className="w-5 h-5 rounded bg-slate-700 border-slate-600 text-blue-600 focus:ring-blue-500"
                />
              </div>
              <div>
                <label className="text-slate-300 block mb-1">快捷键</label>
                <input
                  type="text"
                  value={settings.capture_hotkey}
                  onChange={(e) => setSettings({ ...settings, capture_hotkey: e.target.value })}
                  className="w-full px-3 py-2 bg-slate-900 border border-slate-600 rounded-lg text-white focus:border-blue-500 focus:outline-none"
                />
              </div>
            </div>
          </section>

          {/* AI 设置 */}
          <section>
            <h3 className="text-lg font-semibold text-white mb-3">AI 设置</h3>
            <div className="space-y-3">
              <div>
                <label className="text-slate-300 block mb-1">服务商</label>
                <select
                  value={settings.ai_config.provider}
                  onChange={(e) =>
                    setSettings({
                      ...settings,
                      ai_config: { ...settings.ai_config, provider: e.target.value },
                    })
                  }
                  className="w-full px-3 py-2 bg-slate-900 border border-slate-600 rounded-lg text-white focus:border-blue-500 focus:outline-none"
                >
                  <option value="Ollama">Ollama (本地)</option>
                  <option value="SiliconFlow">硅基流动</option>
                  <option value="OpenAI">OpenAI</option>
                  <option value="Custom">自定义接口</option>
                </select>
              </div>

              <div>
                <label className="text-slate-300 block mb-1">API 地址</label>
                <input
                  type="text"
                  value={settings.ai_config.endpoint}
                  onChange={(e) =>
                    setSettings({
                      ...settings,
                      ai_config: { ...settings.ai_config, endpoint: e.target.value },
                    })
                  }
                  className="w-full px-3 py-2 bg-slate-900 border border-slate-600 rounded-lg text-white focus:border-blue-500 focus:outline-none"
                  placeholder="http://localhost:11434"
                />
              </div>

              <div>
                <label className="text-slate-300 block mb-1">模型</label>
                <input
                  type="text"
                  value={settings.ai_config.model}
                  onChange={(e) =>
                    setSettings({
                      ...settings,
                      ai_config: { ...settings.ai_config, model: e.target.value },
                    })
                  }
                  className="w-full px-3 py-2 bg-slate-900 border border-slate-600 rounded-lg text-white focus:border-blue-500 focus:outline-none"
                  placeholder="llava"
                />
              </div>

              {settings.ai_config.provider !== 'Ollama' && (
                <div>
                  <label className="text-slate-300 block mb-1">API 密钥</label>
                  <input
                    type="password"
                    value={settings.ai_config.api_key || ''}
                    onChange={(e) =>
                      setSettings({
                        ...settings,
                        ai_config: { ...settings.ai_config, api_key: e.target.value || null },
                      })
                    }
                    className="w-full px-3 py-2 bg-slate-900 border border-slate-600 rounded-lg text-white focus:border-blue-500 focus:outline-none"
                    placeholder="sk-..."
                  />
                </div>
              )}
            </div>
          </section>

          {/* 输出设置 */}
          <section>
            <h3 className="text-lg font-semibold text-white mb-3">输出设置</h3>
            <div>
              <label className="text-slate-300 block mb-1">截图保存目录</label>
              <input
                type="text"
                value={settings.output_directory}
                onChange={(e) => setSettings({ ...settings, output_directory: e.target.value })}
                className="w-full px-3 py-2 bg-slate-900 border border-slate-600 rounded-lg text-white focus:border-blue-500 focus:outline-none"
              />
            </div>
          </section>
        </div>

        {/* 底部按钮 */}
        <div className="flex items-center justify-end gap-2 p-4 border-t border-slate-700">
          <button
            onClick={onClose}
            className="px-4 py-2 text-slate-300 hover:bg-slate-700 rounded-lg transition-colors"
          >
            取消
          </button>
          <button
            onClick={saveSettings}
            disabled={isSaving}
            className="flex items-center gap-2 px-4 py-2 bg-blue-600 hover:bg-blue-700 disabled:opacity-50 text-white rounded-lg transition-colors"
          >
            <Save className="w-4 h-4" />
            {isSaving ? '保存中...' : '保存'}
          </button>
        </div>
      </div>
    </div>
  )
}
