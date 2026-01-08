import { useState } from 'react'
import { Sparkles, Trash2, GripVertical, Edit2, Check, X } from 'lucide-react'
import { useSortable } from '@dnd-kit/sortable'
import { CSS } from '@dnd-kit/utilities'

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

interface StepCardProps {
  step: TutorialStep
  index: number
  onUpdateDescription: (description: string) => void
  onGenerateAi: () => void
  onDelete: () => void
}

export default function StepCard({ step, index, onUpdateDescription, onGenerateAi, onDelete }: StepCardProps) {
  const [isEditing, setIsEditing] = useState(false)
  const [editedDescription, setEditedDescription] = useState(step.description)
  const [isGenerating, setIsGenerating] = useState(false)

  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    transition,
    isDragging,
  } = useSortable({ id: step.id })

  const style = {
    transform: CSS.Transform.toString(transform),
    transition,
    opacity: isDragging ? 0.5 : 1,
  }

  const handleSave = () => {
    onUpdateDescription(editedDescription)
    setIsEditing(false)
  }

  const handleCancel = () => {
    setEditedDescription(step.description)
    setIsEditing(false)
  }

  const handleGenerateAi = async () => {
    setIsGenerating(true)
    try {
      await onGenerateAi()
    } finally {
      setIsGenerating(false)
    }
  }

  const imageSource = step.screenshot_base64
    ? `data:image/png;base64,${step.screenshot_base64}`
    : step.screenshot_path

  const actionTypeMap: Record<string, string> = {
    'Manual': '手动',
    'Click': '点击',
    'RightClick': '右键点击',
    'Scroll': '滚动',
  }

  const getActionTypeLabel = (actionType: string) => {
    if (actionType.startsWith('KeyPress')) {
      return `按键 ${actionType.replace('KeyPress(', '').replace(')', '')}`
    }
    return actionTypeMap[actionType] || actionType
  }

  return (
    <div
      ref={setNodeRef}
      style={style}
      className={`bg-slate-800/50 border border-slate-700 rounded-xl overflow-hidden hover:border-slate-600 transition-colors ${isDragging ? 'ring-2 ring-blue-500' : ''}`}
    >
      <div className="flex">
        {/* 拖拽手柄 */}
        <div className="flex flex-col items-center justify-start py-4 px-3 bg-slate-900/50">
          <div {...attributes} {...listeners} className="cursor-grab mb-2">
            <GripVertical className="w-4 h-4 text-slate-500" />
          </div>
          <div className="w-8 h-8 bg-blue-600 rounded-full flex items-center justify-center text-white font-bold text-sm">
            {index + 1}
          </div>
        </div>

        {/* 截图 */}
        <div className="w-64 flex-shrink-0 p-3">
          <img
            src={imageSource}
            alt={`步骤 ${index + 1}`}
            className="w-full h-40 object-cover rounded-lg border border-slate-600"
          />
          <div className="mt-2 flex items-center justify-between text-xs text-slate-400">
            <span>{getActionTypeLabel(step.action_type)}</span>
            {step.click_position && (
              <span>({step.click_position[0]}, {step.click_position[1]})</span>
            )}
          </div>
        </div>

        {/* 描述 */}
        <div className="flex-1 p-4">
          <div className="flex items-start justify-between mb-2">
            <h3 className="text-lg font-semibold text-white">步骤 {index + 1}</h3>
            <div className="flex items-center gap-1">
              <button
                onClick={handleGenerateAi}
                disabled={isGenerating}
                className="p-1.5 text-purple-400 hover:bg-purple-500/20 rounded-lg transition-colors disabled:opacity-50"
                title="AI 生成描述"
              >
                <Sparkles className={`w-4 h-4 ${isGenerating ? 'animate-pulse' : ''}`} />
              </button>
              <button
                onClick={() => setIsEditing(true)}
                className="p-1.5 text-slate-400 hover:bg-slate-700 rounded-lg transition-colors"
                title="编辑"
              >
                <Edit2 className="w-4 h-4" />
              </button>
              <button
                onClick={onDelete}
                className="p-1.5 text-red-400 hover:bg-red-500/20 rounded-lg transition-colors"
                title="删除"
              >
                <Trash2 className="w-4 h-4" />
              </button>
            </div>
          </div>

          {isEditing ? (
            <div className="space-y-2">
              <textarea
                value={editedDescription}
                onChange={(e) => setEditedDescription(e.target.value)}
                className="w-full h-24 px-3 py-2 bg-slate-900 border border-slate-600 rounded-lg text-white text-sm resize-none focus:border-blue-500 focus:outline-none"
                placeholder="描述这个步骤..."
              />
              <div className="flex items-center gap-2">
                <button
                  onClick={handleSave}
                  className="flex items-center gap-1 px-3 py-1.5 bg-green-600 hover:bg-green-700 text-white text-sm rounded-lg transition-colors"
                >
                  <Check className="w-3 h-3" />
                  保存
                </button>
                <button
                  onClick={handleCancel}
                  className="flex items-center gap-1 px-3 py-1.5 bg-slate-700 hover:bg-slate-600 text-white text-sm rounded-lg transition-colors"
                >
                  <X className="w-3 h-3" />
                  取消
                </button>
              </div>
            </div>
          ) : (
            <p className="text-slate-300 text-sm">
              {step.description || (
                <span className="text-slate-500 italic">
                  暂无描述。点击 AI 按钮自动生成，或手动编辑。
                </span>
              )}
            </p>
          )}

          <div className="mt-3 text-xs text-slate-500">
            {new Date(step.timestamp).toLocaleString('zh-CN')}
          </div>
        </div>
      </div>
    </div>
  )
}
