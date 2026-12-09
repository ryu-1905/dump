import { getMockExamDescription } from '#lib/mocks/fixtures';
import type {
	ExamAnswerRecord,
	ExamDetail,
	ExamMockExamSummary,
	ExamQuestion,
	ExamQuestionTypeSummary,
	ExamSummary,
	ExamTopic,
	PracticeScopeParams,
	QuestionFilter,
	QuestionType
} from '#lib/types/exam';

export const buildMockTopics = (exam: ExamSummary): ExamTopic[] => {
	if (exam.id === 'mb-330') {
		return [
			{
				id: 'pim',
				name: {
					en: 'Implement Product Information Management',
					vi: 'Triển khai quản lý thông tin sản phẩm'
				},
				questionCount: 30
			},
			{
				id: 'inv',
				name: {
					en: 'Implement Inventory Management',
					vi: 'Triển khai quản lý tồn kho'
				},
				questionCount: 35
			},
			{
				id: 'scp',
				name: {
					en: 'Implement Supply Chain Processes',
					vi: 'Triển khai quy trình chuỗi cung ứng'
				},
				questionCount: 30
			},
			{
				id: 'wms',
				name: {
					en: 'Implement Warehouse & Transportation Management',
					vi: 'Triển khai quản lý kho và vận chuyển'
				},
				questionCount: 25
			}
		];
	}

	const q1 = Math.round(exam.totalQuestions * 0.3);
	const q2 = Math.round(exam.totalQuestions * 0.25);
	const q3 = Math.round(exam.totalQuestions * 0.25);
	const q4 = Math.max(1, exam.totalQuestions - (q1 + q2 + q3));

	return [
		{
			id: 'core',
			name: { en: 'Core Architecture & Configuration', vi: 'Kiến trúc cốt lõi & cấu hình' },
			questionCount: q1
		},
		{
			id: 'ops',
			name: { en: 'Operations, Monitoring & Maintenance', vi: 'Vận hành, giám sát & bảo trì' },
			questionCount: q2
		},
		{
			id: 'sec',
			name: { en: 'Security, Identity & Compliance', vi: 'Bảo mật, định danh & tuân thủ' },
			questionCount: q3
		},
		{
			id: 'adv',
			name: { en: 'Troubleshooting & Best Practices', vi: 'Xử lý sự cố & phương pháp tối ưu' },
			questionCount: q4
		}
	];
};

export const buildMockQuestions = (
	exam: ExamSummary,
	topics: readonly ExamTopic[]
): ExamQuestion[] => {
	const labels = ['A', 'B', 'C', 'D'] as const;
	const topicIds: string[] = [];
	for (const topic of topics) {
		for (let i = 0; i < topic.questionCount; i++) {
			topicIds.push(topic.id);
		}
	}

	return Array.from({ length: exam.totalQuestions }, (_, idx) => {
		const index = idx + 1;
		const multipleChoice = index % 5 === 0;
		const correctOptionIds = multipleChoice ? ['a', 'c'] : [labels[idx % 4].toLowerCase()];
		const topicId = topicIds[idx] ?? topics[0]?.id ?? 'general';
		const isMb330First = index === 1 && exam.id === 'mb-330';

		return {
			id: `${exam.id}-q-${index}`,
			topicId,
			index,
			questionType: multipleChoice ? 'multiple_choice' : 'single_choice',
			prompt: {
				en: isMb330First
					? 'A company uses Dynamics 365 Supply Chain Management. You need to configure warehouse location directives so put-away work selects bulk locations only when pallet quantities are received. Which setup should you configure?'
					: `[${exam.code}] Sample question #${index}: Which configuration best satisfies the operational requirement described for ${exam.title}?`,
				vi: isMb330First
					? 'Một công ty sử dụng Dynamics 365 Supply Chain Management. Bạn cần cấu hình chỉ dẫn vị trí kho (location directives) để công việc cất hàng chỉ chọn khu vực bulk khi nhận đủ số lượng theo pallet. Bạn nên cấu hình thiết lập nào?'
					: `[${exam.code}] Câu hỏi mẫu #${index}: Cấu hình nào đáp ứng tốt nhất yêu cầu vận hành cho ${exam.title}?`
			},
			spec: {
				requiredCount: multipleChoice ? 2 : 1,
				options: labels.map((label) => ({
					id: label.toLowerCase(),
					label,
					text: {
						en: isMb330First
							? ({
									A: 'Configure a location directive line with Restrict by unit set to Pallet.',
									B: 'Enable Allow split on the work template.',
									C: 'Assign a fixed picking location to the item.',
									D: 'Set the warehouse inventory status to Blocked.'
								}[label] ?? '')
							: `Option ${label} for ${exam.code} question #${index}`,
						vi: isMb330First
							? ({
									A: 'Cấu hình dòng location directive với trường Restrict by unit đặt là Pallet.',
									B: 'Bật tùy chọn Allow split trên work template.',
									C: 'Gán một vị trí lấy hàng cố định cho sản phẩm.',
									D: 'Đặt trạng thái tồn kho của kho thành Blocked.'
								}[label] ?? '')
							: `Lựa chọn ${label} cho câu #${index} của đề ${exam.code}`
					}
				}))
			},
			answerKey: correctOptionIds,
			maxPoints: correctOptionIds.length,
			explanation: {
				en: multipleChoice
					? `Options ${correctOptionIds.map((id) => id.toUpperCase()).join(' and ')} are both required for ${exam.code} question #${index}.`
					: `Option ${correctOptionIds[0].toUpperCase()} is correct because it directly enforces the required rule for ${exam.code} question #${index}.`,
				vi: multipleChoice
					? `Cả hai đáp án ${correctOptionIds.map((id) => id.toUpperCase()).join(' và ')} đều cần thiết cho câu #${index} của đề ${exam.code}.`
					: `Đáp án ${correctOptionIds[0].toUpperCase()} đúng vì nó áp dụng trực tiếp quy tắc yêu cầu cho câu #${index} của đề ${exam.code}.`
			},
			keywords: {
				en: isMb330First
					? ['Location directives', 'Restrict by unit', 'Pallet', 'Put-away work']
					: [exam.code, topicId.toUpperCase(), `Rule #${index}`],
				vi: isMb330First
					? ['Chỉ dẫn vị trí kho', 'Giới hạn theo đơn vị', 'Pallet', 'Cất hàng']
					: [exam.code, `Chủ đề ${topicId.toUpperCase()}`, `Quy tắc #${index}`]
			}
		};
	});
};

export const buildSeededAnswers = (
	exam: ExamSummary,
	questions: readonly ExamQuestion[]
): Record<string, ExamAnswerRecord> => {
	const seeded: Record<string, ExamAnswerRecord> = {};
	const count = Math.min(exam.answeredCount, questions.length);
	for (let i = 0; i < count; i++) {
		const q = questions[i];
		const key = Array.isArray(q.answerKey) ? q.answerKey : [];
		seeded[q.id] = {
			questionId: q.id,
			submittedAnswer: key,
			earnedPoints: q.maxPoints,
			maxPoints: q.maxPoints,
			isCorrect: true
		};
	}
	return seeded;
};

export const sliceMockChunk = (
	questions: readonly ExamQuestion[],
	mockExamId: string
): ExamQuestion[] => {
	const match = /^mock-(\d+)$/.exec(mockExamId);
	const num = match ? Number(match[1]) : 1;
	const start = Math.max(0, (num - 1) * 50);
	return questions.slice(start, start + 50);
};

export const resolveScopeQuestions = (
	allQuestions: readonly ExamQuestion[],
	options: PracticeScopeParams & { readonly filter?: QuestionFilter | null },
	answers: Readonly<Record<string, ExamAnswerRecord>>,
	flags: ReadonlySet<string>
): ExamQuestion[] => {
	const mode = options.mode && options.mode !== 'all' ? options.mode : 'all';
	const scopeId = options.id?.trim() || null;
	const pool =
		mode === 'mock' && scopeId ? sliceMockChunk(allQuestions, scopeId) : [...allQuestions];

	return pool.filter((item) => {
		if (mode === 'topic' && scopeId && item.topicId !== scopeId) return false;
		if (mode === 'question_type' && scopeId && item.questionType !== scopeId) return false;
		if (mode === 'case_study' && !scopeId && !item.caseStudyId) return false;
		if (mode === 'case_study' && scopeId && item.caseStudyId !== scopeId) return false;
		if (mode === 'series' && !scopeId && !item.seriesId) return false;
		if (mode === 'series' && scopeId && item.seriesId !== scopeId) return false;
		if (options.filter === 'wrong') {
			const rec = answers[item.id];
			if (!rec || rec.isCorrect) return false;
		}
		if (options.filter === 'flagged' && !flags.has(item.id)) return false;
		return true;
	});
};

const buildMockExamSets = (
	summary: ExamSummary,
	questions: readonly ExamQuestion[],
	answers: Readonly<Record<string, ExamAnswerRecord>>,
	lastIndex: number | null
): ExamMockExamSummary[] => {
	const chunkSize = 50;
	const sets: ExamMockExamSummary[] = [];
	for (let i = 0; i < questions.length; i += chunkSize) {
		const chunk = questions.slice(i, i + chunkSize);
		const num = sets.length + 1;
		const hasLast = lastIndex !== null && chunk.some((q) => q.index === lastIndex);
		sets.push({
			id: `mock-${num}`,
			title: {
				en: `${summary.code} Mock Exam ${num}`,
				vi: `Đề thi thử ${summary.code} số ${num}`
			},
			durationMinutes: 100,
			passingScore: 700,
			questionCount: chunk.length,
			answeredCount: chunk.filter((q) => Boolean(answers[q.id])).length,
			startQuestionIndex: chunk[0]?.index ?? 1,
			continueQuestionIndex: hasLast ? lastIndex : null
		});
	}
	return sets;
};

export const buildExamDetail = (
	examId: string,
	summary: ExamSummary,
	rawTopics: readonly ExamTopic[],
	questions: readonly ExamQuestion[],
	answers: Readonly<Record<string, ExamAnswerRecord>>
): ExamDetail => {
	const lastIndex = summary.lastQuestionIndex;
	const continueQuestion =
		lastIndex && lastIndex >= 1 && lastIndex <= questions.length ? questions[lastIndex - 1] : null;

	const topics: ExamTopic[] = rawTopics.map((topic) => {
		const topicQuestions = questions.filter((q) => q.topicId === topic.id);
		return {
			...topic,
			answeredCount: topicQuestions.filter((q) => Boolean(answers[q.id])).length,
			startQuestionIndex: topicQuestions[0]?.index ?? 1,
			continueQuestionIndex:
				continueQuestion && continueQuestion.topicId === topic.id ? continueQuestion.index : null
		};
	});

	const questionTypes: ExamQuestionTypeSummary[] = (
		[
			'single_choice',
			'multiple_choice',
			'hotspot',
			'drag_drop',
			'simulation'
		] satisfies readonly QuestionType[]
	)
		.map((qt): ExamQuestionTypeSummary | null => {
			const matching = questions.filter((q) => q.questionType === qt);
			if (matching.length === 0) return null;
			return {
				questionType: qt,
				questionCount: matching.length,
				answeredCount: matching.filter((q) => Boolean(answers[q.id])).length,
				startQuestionIndex: matching[0]?.index ?? 1,
				continueQuestionIndex:
					continueQuestion && continueQuestion.questionType === qt ? continueQuestion.index : null
			};
		})
		.filter((x): x is ExamQuestionTypeSummary => x !== null);

	return {
		...summary,
		answeredCount: Object.keys(answers).length,
		description: getMockExamDescription(examId, summary),
		topics,
		questionTypes,
		caseStudies: [],
		questionSeries: [],
		mockExams: buildMockExamSets(summary, questions, answers, continueQuestion?.index ?? null)
	};
};
