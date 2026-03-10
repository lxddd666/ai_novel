import { useState } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { useAuthStore } from '@/stores/authStore'
import Button from '@/components/common/Button'
import Input from '@/components/common/Input'
import styles from './Login.module.css'

export default function Login() {
  const navigate = useNavigate()
  const { login, loading } = useAuthStore()
  const [formData, setFormData] = useState({
    username: '',
    password: '',
  })
  const [error, setError] = useState('')

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    setError('')

    try {
      await login(formData)
      navigate('/app')
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : '登录失败')
    }
  }

  return (
    <div className={styles.container}>
      <div className={styles.card}>
        <div className={styles.logo}>
          <span className={styles.logoIcon}>N</span>
          <h1 className={styles.title}>NovelAI</h1>
        </div>

        <p className={styles.subtitle}>智能小说创作平台</p>

        <form onSubmit={handleSubmit} className={styles.form}>
          {error && <div className={styles.error}>{error}</div>}

          <Input
            label="用户名"
            value={formData.username}
            onChange={(e) => setFormData({ ...formData, username: e.target.value })}
            placeholder="请输入用户名"
            required
          />

          <Input
            label="密码"
            type="password"
            value={formData.password}
            onChange={(e) => setFormData({ ...formData, password: e.target.value })}
            placeholder="请输入密码"
            required
          />

          <Button type="submit" loading={loading} className={styles.button}>
            登录
          </Button>
        </form>

        <p className={styles.footer}>
          还没有账号? <Link to="/register">立即注册</Link>
        </p>
      </div>
    </div>
  )
}
