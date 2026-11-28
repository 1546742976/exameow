export enum QuestionType {
  SingleChoice = 'single_choice',
  MultiChoice = 'multi_choice',
  TrueFalse = 'true_false',
  FillBlank = 'fill_blank',
  ShortAnswer = 'short_answer',
}

export enum Difficulty {
  Easy = 'easy',
  Medium = 'medium',
  Hard = 'hard',
}

export interface QuestionImage {
  /** Content hash (sha256 hex). Image bytes live in IndexedDB under this id. */
  id: string
  mime: 'image/jpeg' | 'image/png'
  width: number
  height: number
}

export interface QuestionMedia {
  /** QuestionImage.id — bytes are stored locally, never in localStorage. */
  id: string
  /** Which field the image belongs to. */
  target: 'stem' | 'option'
  /** Zero-based option index when target === 'option'. */
  optionIndex?: number
}

export interface Question {
  id: string
  type: QuestionType
  stem: string
  options: string[]
  answer: string
  analysis: string
  aiAnalysis?: string
  score?: number
  subject?: string
  chapter?: string
  difficulty?: Difficulty
  media?: QuestionMedia[]
}

export interface PracticeFilter {
  subjects?: string[]
  chapters?: string[]
  includeUnchaptered?: boolean
  difficulties?: Difficulty[]
  types?: QuestionType[]
}

export interface QuestionBank {
  id: string
  name: string
  questions: Question[]
  createdAt: number
  source: 'ai-generated' | 'csv-import' | 'xlsx-import' | 'document-import'
}

export type PracticeMode = 'sequential' | 'random' | 'mock' | 'wrong'

export type WrongSort = 'count-desc' | 'count-asc' | 'time-desc' | 'time-asc'

export interface WrongQuestionEntry {
  questionId: string
  wrongCount: number
  consecutiveCorrect: number
  lastWrongAt: number
  addedAt: number
}

export interface MockExamConfig {
  typeCounts: Record<string, number>
}

export interface PracticeSession {
  bankId: string
  mode: PracticeMode
  questions: { question: Question; userAnswer: string | null; isCorrect: boolean | null; submitted: boolean }[]
  currentIndex: number
  startedAt: number
  finishedAt: number | null
  mockConfig?: MockExamConfig
  filter?: PracticeFilter
}

export interface ExamParams {
  question_types: QuestionType[]
  count: number
  type_counts?: Record<string, number>
  difficulty: Difficulty
  language: string
  topic_filter?: string
  auto_chapter?: boolean
  chapter_names?: string[]
  text?: string
  batch_index?: number
  batch_total?: number
  source_name?: string
  custom_prompt?: string
  max_tokens?: number
}

export type TokenParameter = 'max_tokens' | 'max_completion_tokens'

export type ReasoningEffort = 'minimal' | 'low' | 'medium' | 'high' | 'xhigh' | 'max' | 'none'

export interface AIConfig {
  endpoint: string
  api_key: string
  model: string
  max_tokens?: number
  token_parameter?: TokenParameter
  temperature?: number
  omit_temperature?: boolean
  reasoning_effort?: ReasoningEffort
  extra_prompt?: string
  retries?: number
  timeout_seconds?: number
}

export interface AIRequestOptions {
  max_tokens?: number
  token_parameter: TokenParameter
  temperature?: number
  omit_temperature: boolean
  reasoning_effort?: ReasoningEffort
  extra_prompt?: string
  retries: number
  timeout_seconds?: number
}

export interface ModelInfo {
  id: string
}

export interface AnswerResult {
  answer: string
  analysis: string
}

export interface JudgeParams {
  stem: string
  reference_answer: string
  analysis?: string
  user_answer: string
}

export interface JudgeResult {
  correct: boolean
  feedback: string
}

export interface ExplainParams {
  stem: string
  reference_answer: string
  analysis?: string
}

export interface ExplainResult {
  explanation: string
}

export interface ChatMessage {
  role: 'system' | 'user' | 'assistant'
  content: string
}

export interface McpInfo {
  enabled: boolean
  running?: boolean
  port?: number
  token: string
  url: string
  ws_url: string
  sessions: number
}

