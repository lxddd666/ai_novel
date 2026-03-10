import { useEffect, useState } from 'react'
import { aiConfigApi } from '@/api/aiConfig'
import Button from '@/components/common/Button'
import Card from '@/components/common/Card'
import Modal from '@/components/common/Modal'
import Input from '@/components/common/Input'
import Switch from '@/components/common/Switch'
import Loader from '@/components/common/Loader'
import type { AiConfig, CreateAiConfigRequest } from '@/types'
import styles from './AiConfig.module.css'

const providers = [
  { value: 'openai', label: 'OpenAI' },
  { value: 'anthropic', label: 'Anthropic' },
  { value: 'custom', label: '自定义' },
]

export default function AiConfig() {
  const [configs, setConfigs] = useState<AiConfig[]>([])
  const [loading, setLoading] = useState(true)
  const [isModalOpen, setIsModalOpen] = useState(false)
  const [newConfig, setNewConfig] = useState<CreateAiConfigRequest>({
    name: '',
    provider: 'openai',
    api_key: '',
    base_url: '',
  })
  const [isCreating, setIsCreating] = useState(false)

  useEffect(() => {
    fetchConfigs()
  }, [])

  const fetchConfigs = async () => {
    setLoading(true)
    try {
      const res = await aiConfigApi.list()
      setConfigs(res.data)
    } finally {
      setLoading(false)
    }
  }

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault()
    setIsCreating(true)
    try {
      const res = await aiConfigApi.create(newConfig)
      setConfigs([...configs, res.data])
      setIsModalOpen(false)
      setNewConfig({ name: '', provider: 'openai', api_key: '', base_url: '' })
    } finally {
      setIsCreating(false)
    }
  }

  const handleToggle = async (config: AiConfig, enabled: boolean) => {
    await aiConfigApi.update(config.id, { is_enabled: enabled })
    setConfigs(configs.map((c) => (c.id === config.id ? { ...c, is_enabled: enabled } : c)))
  }

  const handleDelete = async (id: number) => {
    if (confirm('确定要删除这个AI配置吗?')) {
      await aiConfigApi.delete(id)
      setConfigs(configs.filter((c) => c.id !== id))
    }
  }

  if (loading) {
    return (
      <div className={styles.loading}>
        <Loader size="lg" />
      </div>
    )
  }

  return (
    <div className={styles.container}>
      <div className={styles.header}>
        <h1 className={styles.title}>AI模型配置</h1>
        <Button onClick={() => setIsModalOpen(true)}>添加AI配置</Button>
      </div>

      {configs.length === 0 ? (
        <div className={styles.empty}>
          <p>还没有AI配置，快来添加一个吧!</p>
        </div>
      ) : (
        <div className={styles.grid}>
          {configs.map((config) => (
            <Card key={config.id} className={styles.card}>
              <div className={styles.cardHeader}>
                <h3 className={styles.cardTitle}>{config.name}</h3>
                <Switch
                  checked={config.is_enabled}
                  onChange={(enabled) => handleToggle(config, enabled)}
                />
              </div>
              <span className={styles.provider}>
                {providers.find((p) => p.value === config.provider)?.label || config.provider}
              </span>
              {config.base_url && <p className={styles.baseUrl}>{config.base_url}</p>}
              <button className={styles.delete} onClick={() => handleDelete(config.id)}>
                删除
              </button>
            </Card>
          ))}
        </div>
      )}

      <Modal isOpen={isModalOpen} onClose={() => setIsModalOpen(false)} title="添加AI配置">
        <form onSubmit={handleCreate} className={styles.form}>
          <Input
            label="显示名称"
            value={newConfig.name}
            onChange={(e) => setNewConfig({ ...newConfig, name: e.target.value })}
            placeholder="例如: GPT-4"
            required
          />

          <div className={styles.field}>
            <label className={styles.label}>提供商</label>
            <select
              className={styles.select}
              value={newConfig.provider}
              onChange={(e) => setNewConfig({ ...newConfig, provider: e.target.value })}
            >
              {providers.map((p) => (
                <option key={p.value} value={p.value}>
                  {p.label}
                </option>
              ))}
            </select>
          </div>

          <Input
            label="API Key"
            type="password"
            value={newConfig.api_key}
            onChange={(e) => setNewConfig({ ...newConfig, api_key: e.target.value })}
            placeholder="请输入API Key"
            required
          />

          <Input
            label="Base URL (可选)"
            value={newConfig.base_url}
            onChange={(e) => setNewConfig({ ...newConfig, base_url: e.target.value })}
            placeholder="用于自定义API地址"
          />

          <div className={styles.actions}>
            <Button type="button" variant="secondary" onClick={() => setIsModalOpen(false)}>
              取消
            </Button>
            <Button type="submit" loading={isCreating}>
              添加
            </Button>
          </div>
        </form>
      </Modal>
    </div>
  )
}
