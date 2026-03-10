import { useEffect, useState } from 'react'
import { useParams, useNavigate } from 'react-router-dom'
import { chapterApi } from '@/api/chapter'
import Button from '@/components/common/Button'
import Loader from '@/components/common/Loader'
import type { Chapter } from '@/types'
import styles from './index.module.css'

export default function Editor() {
  const { novelId, chapterId } = useParams<{ novelId: string; chapterId: string }>()
  const navigate = useNavigate()
  const [chapter, setChapter] = useState<Chapter | null>(null)
  const [content, setContent] = useState('')
  const [loading, setLoading] = useState(true)
  const [saving, setSaving] = useState(false)

  useEffect(() => {
    if (!chapterId) return
    chapterApi
      .getById(Number(chapterId))
      .then((res) => {
        setChapter(res.data)
        setContent(res.data.content || '')
      })
      .finally(() => setLoading(false))
  }, [chapterId])

  const handleSave = async () => {
    if (!chapterId) return
    setSaving(true)
    try {
      await chapterApi.update(Number(chapterId), { content })
    } finally {
      setSaving(false)
    }
  }

  const handleGenerateOutline = async () => {
    if (!chapterId) return
    if (confirm('确定要使用AI生成大纲吗?')) {
      await chapterApi.generateOutline(Number(chapterId))
    }
  }

  const handleGenerateContent = async () => {
    if (!chapterId) return
    if (confirm('确定要使用AI生成内容吗?')) {
      await chapterApi.generateContent(Number(chapterId))
    }
  }

  if (loading || !chapter) {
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
          <h1 className={styles.title}>第{chapter.chapter_number}章 - {chapter.title}</h1>
          <span className={styles.wordCount}>{content.length} 字</span>
        </div>
        <div className={styles.actions}>
          <Button variant="secondary" onClick={() => navigate(`/app/novels/${novelId}`)}>
            返回
          </Button>
          <Button variant="secondary" onClick={handleGenerateOutline}>
            AI大纲
          </Button>
          <Button variant="secondary" onClick={handleGenerateContent}>
            AI生成
          </Button>
          <Button onClick={handleSave} loading={saving}>
            保存
          </Button>
        </div>
      </div>

      <div className={styles.editor}>
        <textarea
          className={styles.textarea}
          value={content}
          onChange={(e) => setContent(e.target.value)}
          placeholder="开始写作..."
        />
      </div>
    </div>
  )
}
