import type { AIConfig, AnswerResult, ChatMessage, ExamParams, ExplainParams, ExplainResult, JudgeParams, JudgeResult, ModelInfo } from '@exameow/shared'
import { resolveAIOptions } from '@exameow/shared'
import type { ChatStreamHandlers } from '@/utils/chatStream'
import { tauriApi,  } from './bridge'
import { httpApi, type ServerConfigInfo } from './http'
import { isTauri } from '@/utils/platform'
import { useI18nStore } from '@/stores/i18n'

export const api = {
  async importDocumentQuestions(text: string, config: AIConfig, signal: AbortSignal) {
    return (isTauri() ? tauriApi : httpApi).importDocumentQuestions(text, config, signal)
  },

  async getModels(config: AIConfig): Promise<ModelInfo[]> {
    if (isTauri()) {
      return tauriApi.getModels(config.endpoint, config.api_key)
    }
    return httpApi.getModels(config.endpoint, config.api_key)
  },

  async generateExam(
    fileOrPath: File | string,
    params: ExamParams,
    config: AIConfig,
    signal?: AbortSignal,
  ): Promise<{ questions: import('@exameow/shared').Question[] }> {
    if (isTauri()) {
      return tauriApi.generateExam(
        fileOrPath as string,
        params,
        config.endpoint,
        config.api_key,
        config.model,
        resolveAIOptions(config),
        signal,
      )
    }
    return httpApi.generateExam(fileOrPath as File, params, config, signal)
  },

  async answerQuestion(
    question: string,
    language: string,
    config: AIConfig,
    signal?: AbortSignal,
  ): Promise<AnswerResult> {
    if (isTauri()) {
      if (signal?.aborted) throw new DOMException('Cancelled', 'AbortError')
      return tauriApi.answerQuestion(question, language, config.endpoint, config.api_key, config.model, resolveAIOptions(config), signal)
    }
    return httpApi.answerQuestion(question, language, config, signal)
  },

  async judgeAnswer(
    params: JudgeParams,
    language: string,
    config: AIConfig,
    signal?: AbortSignal,
  ): Promise<JudgeResult> {
    if (isTauri()) {
      if (signal?.aborted) throw new DOMException('Cancelled', 'AbortError')
      return tauriApi.judgeAnswer(params, language, config.endpoint, config.api_key, config.model, resolveAIOptions(config), signal)
    }
    return httpApi.judgeAnswer(params, language, config, signal)
  },

  async explainQuestion(
    params: ExplainParams,
    language: string,
    config: AIConfig,
    signal?: AbortSignal,
  ): Promise<ExplainResult> {
    if (isTauri()) {
      if (signal?.aborted) throw new DOMException('Cancelled', 'AbortError')
      return tauriApi.explainQuestion(params, language, config.endpoint, config.api_key, config.model, resolveAIOptions(config), signal)
    }
    return httpApi.explainQuestion(params, language, config, signal)
  },

  async chatStream(
    messages: ChatMessage[],
    config: AIConfig,
    handlers: ChatStreamHandlers,
    signal?: AbortSignal,
  ): Promise<void> {
    if (isTauri()) {
      return tauriApi.chatStream(
        messages,
        config.endpoint,
        config.api_key,
        config.model,
        resolveAIOptions(config),
        handlers,
        signal,
      )
    }
    return httpApi.chatStream(messages, config, handlers, signal)
  },

  async exportCsv(
    questions: import('@exameow/shared').Question[],
    savePath?: string,
    filename?: string,
  ): Promise<void> {
    const locale = useI18nStore().locale
    if (isTauri()) {
      return tauriApi.exportCsv(questions, savePath!, locale)
    }
    return httpApi.exportCsv(questions, filename, locale)
  },

  async exportXlsx(
    questions: import('@exameow/shared').Question[],
    savePath?: string,
    filename?: string,
  ): Promise<void> {
    const locale = useI18nStore().locale
    if (isTauri()) {
      return tauriApi.exportXlsx(questions, savePath!, locale)
    }
    return httpApi.exportXlsx(questions, filename, locale)
  },

  async exportXlsxData(
    questions: import('@exameow/shared').Question[],
  ): Promise<string> {
    return tauriApi.exportXlsxData(questions, useI18nStore().locale)
  },

  async saveConfig(config: AIConfig): Promise<void> {
    if (isTauri()) {
      return tauriApi.saveConfig(config)
    }
    return httpApi.saveConfig(config)
  },

  async loadConfig(): Promise<AIConfig | null> {
    if (isTauri()) {
      return tauriApi.loadConfig()
    }
    return httpApi.loadConfig()
  },

  async getServerInfo(): Promise<ServerConfigInfo | null> {
    if (isTauri()) return null
    return httpApi.getServerInfo()
  },

  async captureScreen(x: number, y: number, w: number, h: number, force = false): Promise<Uint8Array> {
    if (!isTauri()) {
      throw new Error('Screen capture is only available in the desktop/mobile app')
    }
    return tauriApi.captureScreen(x, y, w, h, force)
  },

  async createRecordWindows(): Promise<void> {
    if (!isTauri()) throw new Error('Not available on this platform')
    return tauriApi.createRecordWindows()
  },

  async closeRecordWindows(): Promise<void> {
    if (!isTauri()) throw new Error('Not available on this platform')
    return tauriApi.closeRecordWindows()
  },

  async openAppSettings(): Promise<void> {
    if (!isTauri()) throw new Error('Not available on this platform')
    return tauriApi.openAppSettings()
  },

  async resizeRecordOverlay(w: number, h: number): Promise<void> {
    if (!isTauri()) throw new Error('Not available on this platform')
    return tauriApi.resizeRecordOverlay(w, h)
  },

  async checkScreenPermission(): Promise<boolean> {
    if (!isTauri()) return true
    return tauriApi.checkScreenPermission()
  },

  async requestScreenPermission(): Promise<boolean> {
    if (!isTauri()) return true
    return tauriApi.requestScreenPermission()
  },

  async openScreenRecordingSettings(): Promise<void> {
    if (!isTauri()) return
    return tauriApi.openScreenRecordingSettings()
  },
}
