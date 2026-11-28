import type { QuestionBank } from '@exameow/shared'
import type { DayRecord } from '@/stores/practiceHistory'
import { normalizeBanks } from './dataCompat'
import { getImage, restoreTransferImage } from './mediaStore'

const BANKS = 'exameow-banks'
const HISTORY = 'exameow-practice-history'
const PROGRESS = 'exameow-practice-progress'
const WRONG = 'exameow-wrong-questions'

interface TransferImage {
  id: string
  mime: string
  width: number
  height: number
  bytes: string
}

type Revision = { updatedAt?: number; lastWrongAt?: number }
type Revisions = Record<string, Record<string, Revision>>

export interface TransferData {
  version: 1
  banks: QuestionBank[]
  history: Record<string, DayRecord>
  progress: Revisions
  wrong: Revisions
  images: TransferImage[]
}

function read<T>(key: string, empty: T): T {
  return JSON.parse(localStorage.getItem(key) ?? JSON.stringify(empty)) as T
}

function encodeImage(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onerror = () => reject(reader.error)
    reader.onload = () => resolve(String(reader.result).split(',')[1]!)
    reader.readAsDataURL(blob)
  })
}

export async function createTransfer(): Promise<TransferData> {
  const banks = normalizeBanks(read(BANKS, []))
  const ids = new Set(banks.flatMap(bank => bank.questions.flatMap(question => question.media?.map(item => item.id) ?? [])))
  const images: TransferImage[] = []
  for (const id of ids) {
    const image = await getImage(id)
    if (image) images.push({ id, mime: image.mime, width: image.width, height: image.height, bytes: await encodeImage(image.blob) })
  }
  return { version: 1, banks, history: read(HISTORY, {}), progress: read(PROGRESS, {}), wrong: read(WRONG, {}), images }
}

export function parseTransfer(payload: string): TransferData {
  const value = JSON.parse(payload)
  const isRecord = (item: unknown) => item !== null && typeof item === 'object' && !Array.isArray(item)
  if (value?.version !== 1 || !Array.isArray(value.banks) || !Array.isArray(value.images)
    || !isRecord(value.history) || !isRecord(value.progress) || !isRecord(value.wrong)) {
    throw new Error('不支持的数据格式')
  }
  return { ...value, banks: normalizeBanks(value.banks) }
}

function mergeRevisions(local: Revisions, incoming: Revisions, timestamp: keyof Revision): Revisions {
  const results = new Map(Object.entries(local))
  for (const [bankId, revisions] of Object.entries(incoming)) {
    const entries = new Map(Object.entries(results.get(bankId) ?? {}))
    for (const [questionId, item] of Object.entries(revisions)) {
      const existing = entries.get(questionId)
      if (!existing || Number(item[timestamp]) > Number(existing[timestamp])) entries.set(questionId, item)
    }
    results.set(bankId, Object.fromEntries(entries))
  }
  return Object.fromEntries(results)
}

export async function applyTransfer(data: TransferData): Promise<void> {
  const banks = new Map(normalizeBanks(read(BANKS, [])).map(bank => [bank.id, bank]))
  for (const bank of data.banks) {
    const existing = banks.get(bank.id)
    if (!existing) {
      banks.set(bank.id, bank)
      continue
    }
    const known = new Set(existing.questions.map(question => question.id))
    existing.questions.push(...bank.questions.filter(question => !known.has(question.id)))
  }

  const history = new Map(Object.entries(read<Record<string, DayRecord>>(HISTORY, {})))
  for (const [date, day] of Object.entries(data.history)) {
    const current = history.get(date)
    const byType = new Map(Object.entries(current?.byType ?? {}))
    for (const [type, counts] of Object.entries(day.byType)) {
      const old = byType.get(type)
      byType.set(type, { total: Math.max(old?.total ?? 0, counts.total), correct: Math.max(old?.correct ?? 0, counts.correct) })
    }
    history.set(date, {
      total: Math.max(current?.total ?? 0, day.total, [...byType.values()].reduce((n, item) => n + item.total, 0)),
      correct: Math.max(current?.correct ?? 0, day.correct, [...byType.values()].reduce((n, item) => n + item.correct, 0)),
      byType: Object.fromEntries(byType),
    })
  }

  const writes = new Map([
    [BANKS, JSON.stringify([...banks.values()])],
    [HISTORY, JSON.stringify(Object.fromEntries(history))],
    [PROGRESS, JSON.stringify(mergeRevisions(read(PROGRESS, {}), data.progress, 'updatedAt'))],
    [WRONG, JSON.stringify(mergeRevisions(read(WRONG, {}), data.wrong, 'lastWrongAt'))],
  ])
  for (const image of data.images) await restoreTransferImage(image)
  const original = [...writes.keys()].map(key => [key, localStorage.getItem(key)] as const)
  try {
    for (const [key, value] of writes) localStorage.setItem(key, value)
  } catch (error) {
    for (const [key, value] of original) {
      if (value === null) localStorage.removeItem(key)
      else localStorage.setItem(key, value)
    }
    throw error
  }
}
