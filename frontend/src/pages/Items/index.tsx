import { useEffect, useState } from 'react'
import { useParams, Link } from 'react-router-dom'
import { itemApi } from '@/api/item'
import Button from '@/components/common/Button'
import Card from '@/components/common/Card'
import Modal from '@/components/common/Modal'
import Input from '@/components/common/Input'
import Loader from '@/components/common/Loader'
import type { Item } from '@/types'
import styles from './index.module.css'

export default function Items() {
  const { novelId } = useParams<{ novelId: string }>()
  const [items, setItems] = useState<Item[]>([])
  const [loading, setLoading] = useState(true)
  const [isModalOpen, setIsModalOpen] = useState(false)
  const [newItem, setNewItem] = useState({ name: '', category: '' })
  const [isCreating, setIsCreating] = useState(false)

  useEffect(() => {
    if (!novelId) return
    setLoading(true)
    itemApi
      .list(Number(novelId))
      .then((res) => setItems(res.data))
      .finally(() => setLoading(false))
  }, [novelId])

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault()
    if (!novelId) return

    setIsCreating(true)
    try {
      const res = await itemApi.create(Number(novelId), {
        name: newItem.name,
        category: newItem.category || undefined,
      })
      setItems([...items, res.data])
      setIsModalOpen(false)
      setNewItem({ name: '', category: '' })
    } finally {
      setIsCreating(false)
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
        <h1 className={styles.title}>物品档案馆</h1>
        <Button onClick={() => setIsModalOpen(true)}>创建物品</Button>
      </div>

      {items.length === 0 ? (
        <div className={styles.empty}>
          <p>还没有物品，快来创建第一个物品吧!</p>
        </div>
      ) : (
        <div className={styles.timeline}>
          {items.map((item) => (
            <Link
              key={item.id}
              to={`/app/novels/${novelId}/items/${item.id}`}
              className={styles.link}
            >
              <Card hover className={styles.card}>
                <div className={styles.itemIcon}>
                  {item.image_url ? (
                    <img src={item.image_url} alt={item.name} />
                  ) : (
                    <span>🎁</span>
                  )}
                </div>
                <div className={styles.itemInfo}>
                  <h3 className={styles.itemName}>{item.name}</h3>
                  {item.category && <span className={styles.category}>{item.category}</span>}
                  <p className={styles.description}>{item.description || '暂无描述'}</p>
                </div>
              </Card>
            </Link>
          ))}
        </div>
      )}

      <Modal isOpen={isModalOpen} onClose={() => setIsModalOpen(false)} title="创建物品">
        <form onSubmit={handleCreate} className={styles.form}>
          <Input
            label="物品名称"
            value={newItem.name}
            onChange={(e) => setNewItem({ ...newItem, name: e.target.value })}
            placeholder="请输入物品名称"
            required
          />
          <Input
            label="分类"
            value={newItem.category}
            onChange={(e) => setNewItem({ ...newItem, category: e.target.value })}
            placeholder="武器/道具/货币/其他"
          />
          <div className={styles.actions}>
            <Button type="button" variant="secondary" onClick={() => setIsModalOpen(false)}>
              取消
            </Button>
            <Button type="submit" loading={isCreating}>
              创建
            </Button>
          </div>
        </form>
      </Modal>
    </div>
  )
}
