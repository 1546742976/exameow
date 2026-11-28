import type { QuestionMedia } from '@exameow/shared'

export function countQuestionImages(questions: { media?: QuestionMedia[] }[]): number {
  return questions.reduce((sum, q) => sum + (q.media?.length ?? 0), 0)
}
