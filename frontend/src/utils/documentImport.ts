import type { AIConfig, Question } from '@exameow/shared'
import { api } from '@/api'
import { splitTextChunk } from './chunking'
import { parseBrowserFile } from './fileParser'

const CHUNK_LIMIT = 8000
const ANSWER_HEADING = /^[ \t]*(?:参考答案(?:及解析)?|答案(?:与解析|及解析)?|answer key|answers)[ \t]*[:：]?[ \t]*$/gim

async function readDocument(file: File, signal: AbortSignal, onProgress: (status: string) => void) {
  const extension = file.name.split('.').pop()?.toLowerCase()
  if (extension === 'doc') {
    const { default: readLegacyWord } = await import('@/vendor/legacyWord/docToText.js')
    const text = readLegacyWord(await file.arrayBuffer())
    if (text === null) throw new Error('无法读取该 .doc 文件，请在 Word 中另存为 .docx 后重试。')
    return text
  }
  if (extension === 'pdf') {
    const { extractPdfTextWithOcr } = await import('./pdfParser')
    return extractPdfTextWithOcr(file, (page, pages) => onProgress(`PDF ${page}/${pages}`), signal, true)
  }
  return parseBrowserFile(file)
}

export async function importDocument(
  file: File, config: AIConfig, signal: AbortSignal, onProgress: (status: string) => void,
): Promise<Question[]> {
  const text = (await readDocument(file, signal, onProgress)).trim()
  signal.throwIfAborted()
  if (!text) throw new Error('文档中没有可读取的文字。')

  const heading = text.length > CHUNK_LIMIT ? [...text.matchAll(ANSWER_HEADING)].at(-1) : undefined
  const answerKey = heading?.index ? text.slice(heading.index) : ''
  const chunks = [answerKey ? text.slice(0, heading!.index) : text]
  for (let i = 0; i < chunks.length; i++) {
    while (chunks[i]!.length > CHUNK_LIMIT) {
      const chunk = chunks[i]!
      const halves = splitTextChunk(chunk)
      if (halves.some(half => half.length >= chunk.length)) {
        const midpoint = Math.floor(chunk.length / 2)
        halves[0] = chunk.slice(0, midpoint)
        halves[1] = chunk.slice(midpoint)
      }
      chunks.splice(i, 1, ...halves)
    }
  }
  const questions = new Map<string, Question>()
  for (const [index, chunk] of chunks.entries()) {
    signal.throwIfAborted()
    onProgress(`AI ${index + 1}/${chunks.length}`)
    const prompt = JSON.stringify({
      excerpt: chunk,
      continuation: chunks[index + 1]?.slice(0, 700),
      answerKey: answerKey || undefined,
    })
    for (const question of await api.importDocumentQuestions(prompt, config, signal)) {
      const key = JSON.stringify([question.chapter, question.stem.trim().replace(/\s+/g, ' '), question.options])
      if (!questions.has(key) || !questions.get(key)!.answer.trim()) questions.set(key, question)
    }
  }
  signal.throwIfAborted()
  return [...questions.values()]
}

export function hasDocumentAnswer(question: Question): boolean {
  const answer = question.answer.trim()
  if (question.type === 'true_false') return /^(?:true|false|对|错|正确|错误|是|否|√|×)$/i.test(answer)
  if (question.type !== 'single_choice' && question.type !== 'multi_choice') return Boolean(answer)
  const letters = [...answer.toUpperCase().replace(/[\s,，、]/g, '')]
  return question.options.filter(option => option.trim()).length >= 2
    && letters.length >= (question.type === 'multi_choice' ? 2 : 1)
    && (question.type !== 'single_choice' || letters.length === 1)
    && new Set(letters).size === letters.length
    && letters.every(letter => /^[A-H]$/.test(letter) && Boolean(question.options[letter.charCodeAt(0) - 65]?.trim()))
}
