import { useEffect, useState } from 'react'
import { useParams, useNavigate, Link } from 'react-router-dom'
import { useNovelStore } from '@/stores/novelStore'
import { chapterApi } from '@/api/chapter'
import Button from '@/components/common/Button'
import Card from '@/components/common/Card'
import Modal from '@/components/common/Modal'
import Input from '@/components/common/Input'
import Loader from '@/components/common/Loader'
import type { Chapter } from '@/types'
import styles from './Detail.module.css'

export default function NovelDetail() {
  const { id } = useParams<{ id: string }>()
  const navigate = useNavigate()
  const { novels, fetchNovels, setCurrentNovel, currentNovel } = useNovelStore()
  const [chapters, setChapters] = useState<Chapter[]>([])
  const [loading, setLoading] = useState(true)
  const [isModalOpen, setIsModalOpen] = useState(false)
  const [newChapter, setNewChapter] = useState({ title: '' })
  const [isCreating, setIsCreating] = useState(false)

  useEffect(() => {
    fetchNovels()
  }, [fetchNovels])

  useEffect(() => {
    const novel = novels.find((n) => n.id === Number(id))
    if (novel) {
      setCurrentNovel(novel)
    }
  }, [novels, id, setCurrentNovel])

  useEffect(() => {
    if (!id) return
    setLoading(true)
    chapterApi
      .list(Number(id))
      .then((res) => setChapters(res.data))
      .finally(() => setLoading(false))
  }, [id])

  const handleCreateChapter = async (e: React.FormEvent) => {
    e.preventDefault()
    if (!id) return

    setIsCreating(true)
    try {
      const chapter = await chapterApi.create(Number(id), {
        chapter_number: chapters.length + 1,
        title: newChapter.title,
      })
      setChapters([...chapters, chapter.data])
      setIsModalOpen(false)
      setNewChapter({ title: '' })
    } finally {
      setIsCreating(false)
    }
  }

  if (loading || !currentNovel) {
    return (
      <div className={styles.loading}>
        <Loader size="lg" />
      </div>
    )
  }

  return (
    <div className={styles.container}>
      <div className={styles.header}>
        <div>
          <h1 className={styles.title}>{currentNovel.title}</h1>
          <p className={styles.description}>{currentNovel.description || '暂无简介'}</p>
        </div>
        <Button onClick={() => setIsModalOpen(true)}>新建章节</Button>
      </div>

      <div className={styles.nav}>
        <Link to={`/app/novels/${id}/characters`} className={styles.navItem}>
          角色画廊
        </Link>
        <Link to={`/app/novels/${id}/items`} className={styles.navItem}>
          物品档案馆
        </Link>
        <Link to={`/app/novels/${id}/plot`} className={styles.navItem}>
          情节线索板
        </Link>
      </div>

      <h2 className={styles.sectionTitle}>章节列表</h2>

      {chapters.length === 0 ? (
        <div className={styles.empty}>
          <p>还没有章节，快来创建第一个章节吧!</p>
        </div>
      ) : (
        <div className={styles.chapters}>
          {chapters.map((chapter) => (
            <Card
              key={chapter.id}
              hover
              className={styles.chapterCard}
              onClick={() => navigate(`/app/novels/${id}/chapters/${chapter.id}`)}
            >
              <div className={styles.chapterNumber}>第{chapter.chapter_number}章</div>
              <h3 className={styles.chapterTitle}>{chapter.title}</h3>
              <div className={styles.chapterMeta}>
                <span>{chapter.word_count} 字</span>
                <span className={`${styles.status} ${styles[`status${chapter.status}`]}`}>
                  {chapter.status === 0 ? '未开始' : chapter.status === 1 ? '大纲生成中' : chapter.status === 2 ? '内容生成中' : '已完成'}
                </span>
              </div>
            </Card>
          ))}
        </div>
      )}

      <Modal isOpen={isModalOpen} onClose={() => setIsModalOpen(false)} title="创建章节">
        <form onSubmit={handleCreateChapter} className={styles.form}>
          <Input
            label="章节标题"
            value={newChapter.title}
            onChange={(e) => setNewChapter({ ...newChapter, title: e.target.value })}
            placeholder="请输入章节标题"
            required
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
