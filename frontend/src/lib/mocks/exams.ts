import {
	getExamStatus,
	type DeleteQuestionNoteResponse,
	type ExamAnswerRecord,
	type ExamDetail,
	type ExamListParams,
	type ExamMockExamSummary,
	type ExamQuestion,
	type ExamQuestionPayload,
	type ExamQuestionTypeSummary,
	type ExamSummary,
	type ExamTopic,
	type FlagQuestionRequest,
	type FlagQuestionResponse,
	type MockExamQuestionReportItem,
	type MockExamReport,
	type MockExamTopicReport,
	type PaginatedExamsResponse,
	type QuestionFilter,
	type QuestionNavItem,
	type QuestionNavStatus,
	type QuestionNote,
	type QuestionType,
	type ResetExamResponse,
	type ResetQuestionResponse,
	type SubmitAnswerRequest,
	type VoteNoteResponse
} from '#lib/types/exam';

const MOCK_EXAMS: ExamSummary[] = [
	{
		id: 'mb-330',
		code: 'MB-330',
		title: 'Microsoft Dynamics 365 Supply Chain Management',
		vendor: 'Microsoft',
		totalQuestions: 120,
		answeredCount: 42,
		lastQuestionIndex: 43,
		updatedAt: '2026-11-20'
	},
	{
		id: 'az-104',
		code: 'AZ-104',
		title: 'Microsoft Azure Administrator',
		vendor: 'Microsoft',
		totalQuestions: 95,
		answeredCount: 95,
		lastQuestionIndex: null,
		updatedAt: '2026-11-15'
	},
	{
		id: 'saa-c03',
		code: 'SAA-C03',
		title: 'AWS Certified Solutions Architect - Associate',
		vendor: 'AWS',
		totalQuestions: 130,
		answeredCount: 0,
		lastQuestionIndex: null,
		updatedAt: '2026-11-10'
	},
	{
		id: 'az-305',
		code: 'AZ-305',
		title: 'Designing Microsoft Azure Infrastructure Solutions',
		vendor: 'Microsoft',
		totalQuestions: 110,
		answeredCount: 25,
		lastQuestionIndex: 26,
		updatedAt: '2026-11-08'
	},
	{
		id: 'dva-c02',
		code: 'DVA-C02',
		title: 'AWS Certified Developer - Associate',
		vendor: 'AWS',
		totalQuestions: 105,
		answeredCount: 105,
		lastQuestionIndex: null,
		updatedAt: '2026-11-05'
	},
	{
		id: 'mb-310',
		code: 'MB-310',
		title: 'Microsoft Dynamics 365 Finance',
		vendor: 'Microsoft',
		totalQuestions: 100,
		answeredCount: 0,
		lastQuestionIndex: null,
		updatedAt: '2026-11-03'
	},
	{
		id: 'mb-800',
		code: 'MB-800',
		title: 'Microsoft Dynamics 365 Business Central Functional Consultant',
		vendor: 'Microsoft',
		totalQuestions: 85,
		answeredCount: 18,
		lastQuestionIndex: 19,
		updatedAt: '2026-11-01'
	},
	{
		id: 'ace-gcp',
		code: 'GCP-ACE',
		title: 'Google Cloud Associate Cloud Engineer',
		vendor: 'Google Cloud',
		totalQuestions: 90,
		answeredCount: 0,
		lastQuestionIndex: null,
		updatedAt: '2026-10-28'
	},
	{
		id: 'pca-gcp',
		code: 'GCP-PCA',
		title: 'Google Cloud Professional Cloud Architect',
		vendor: 'Google Cloud',
		totalQuestions: 115,
		answeredCount: 115,
		lastQuestionIndex: null,
		updatedAt: '2026-10-25'
	},
	{
		id: 'sy0-701',
		code: 'SY0-701',
		title: 'CompTIA Security+ Certification',
		vendor: 'CompTIA',
		totalQuestions: 140,
		answeredCount: 60,
		lastQuestionIndex: 61,
		updatedAt: '2026-10-22'
	},
	{
		id: 'n10-009',
		code: 'N10-009',
		title: 'CompTIA Network+ Certification',
		vendor: 'CompTIA',
		totalQuestions: 100,
		answeredCount: 0,
		lastQuestionIndex: null,
		updatedAt: '2026-10-18'
	},
	{
		id: 'pl-300',
		code: 'PL-300',
		title: 'Microsoft Power BI Data Analyst',
		vendor: 'Microsoft',
		totalQuestions: 80,
		answeredCount: 80,
		lastQuestionIndex: null,
		updatedAt: '2026-10-14'
	},
	{
		id: 'sap-c02',
		code: 'SAP-C02',
		title: 'AWS Certified Solutions Architect - Professional',
		vendor: 'AWS',
		totalQuestions: 150,
		answeredCount: 12,
		lastQuestionIndex: 13,
		updatedAt: '2026-10-10'
	},
	{
		id: 'cka-k8s',
		code: 'CKA',
		title: 'Certified Kubernetes Administrator',
		vendor: 'CNCF',
		totalQuestions: 75,
		answeredCount: 0,
		lastQuestionIndex: null,
		updatedAt: '2026-10-05'
	},
	{
		id: 'ckad-k8s',
		code: 'CKAD',
		title: 'Certified Kubernetes Application Developer',
		vendor: 'CNCF',
		totalQuestions: 80,
		answeredCount: 24,
		lastQuestionIndex: 25,
		updatedAt: '2026-10-04'
	},
	{
		id: 'cks-k8s',
		code: 'CKS',
		title: 'Certified Kubernetes Security Specialist',
		vendor: 'CNCF',
		totalQuestions: 70,
		answeredCount: 70,
		lastQuestionIndex: null,
		updatedAt: '2026-10-02'
	},
	{
		id: 'az-204',
		code: 'AZ-204',
		title: 'Developing Solutions for Microsoft Azure',
		vendor: 'Microsoft',
		totalQuestions: 110,
		answeredCount: 55,
		lastQuestionIndex: 56,
		updatedAt: '2026-09-29'
	},
	{
		id: 'az-400',
		code: 'AZ-400',
		title: 'Designing and Implementing Microsoft DevOps Solutions',
		vendor: 'Microsoft',
		totalQuestions: 125,
		answeredCount: 0,
		lastQuestionIndex: null,
		updatedAt: '2026-09-27'
	},
	{
		id: 'az-500',
		code: 'AZ-500',
		title: 'Microsoft Azure Security Technologies',
		vendor: 'Microsoft',
		totalQuestions: 105,
		answeredCount: 105,
		lastQuestionIndex: null,
		updatedAt: '2026-09-24'
	},
	{
		id: 'sc-300',
		code: 'SC-300',
		title: 'Microsoft Identity and Access Administrator',
		vendor: 'Microsoft',
		totalQuestions: 90,
		answeredCount: 15,
		lastQuestionIndex: 16,
		updatedAt: '2026-09-20'
	},
	{
		id: 'dp-203',
		code: 'DP-203',
		title: 'Data Engineering on Microsoft Azure',
		vendor: 'Microsoft',
		totalQuestions: 115,
		answeredCount: 0,
		lastQuestionIndex: null,
		updatedAt: '2026-09-18'
	},
	{
		id: 'ai-102',
		code: 'AI-102',
		title: 'Designing and Implementing a Microsoft Azure AI Solution',
		vendor: 'Microsoft',
		totalQuestions: 95,
		answeredCount: 38,
		lastQuestionIndex: 39,
		updatedAt: '2026-09-15'
	},
	{
		id: 'soa-c02',
		code: 'SOA-C02',
		title: 'AWS Certified SysOps Administrator - Associate',
		vendor: 'AWS',
		totalQuestions: 120,
		answeredCount: 120,
		lastQuestionIndex: null,
		updatedAt: '2026-09-12'
	},
	{
		id: 'dop-c02',
		code: 'DOP-C02',
		title: 'AWS Certified DevOps Engineer - Professional',
		vendor: 'AWS',
		totalQuestions: 135,
		answeredCount: 30,
		lastQuestionIndex: 31,
		updatedAt: '2026-09-10'
	},
	{
		id: 'scs-c02',
		code: 'SCS-C02',
		title: 'AWS Certified Security - Specialty',
		vendor: 'AWS',
		totalQuestions: 100,
		answeredCount: 0,
		lastQuestionIndex: null,
		updatedAt: '2026-09-07'
	},
	{
		id: 'ans-c01',
		code: 'ANS-C01',
		title: 'AWS Certified Advanced Networking - Specialty',
		vendor: 'AWS',
		totalQuestions: 95,
		answeredCount: 0,
		lastQuestionIndex: null,
		updatedAt: '2026-09-04'
	},
	{
		id: 'pde-gcp',
		code: 'GCP-PDE',
		title: 'Google Cloud Professional Data Engineer',
		vendor: 'Google Cloud',
		totalQuestions: 110,
		answeredCount: 64,
		lastQuestionIndex: 65,
		updatedAt: '2026-09-01'
	},
	{
		id: 'pcse-gcp',
		code: 'GCP-PCSE',
		title: 'Google Cloud Professional Cloud Security Engineer',
		vendor: 'Google Cloud',
		totalQuestions: 90,
		answeredCount: 90,
		lastQuestionIndex: null,
		updatedAt: '2026-08-28'
	},
	{
		id: 'a0-220-1101',
		code: '220-1101',
		title: 'CompTIA A+ Core 1 Hardware & Networking',
		vendor: 'CompTIA',
		totalQuestions: 130,
		answeredCount: 0,
		lastQuestionIndex: null,
		updatedAt: '2026-08-25'
	},
	{
		id: 'cs0-003',
		code: 'CS0-003',
		title: 'CompTIA Cybersecurity Analyst (CySA+)',
		vendor: 'CompTIA',
		totalQuestions: 105,
		answeredCount: 44,
		lastQuestionIndex: 45,
		updatedAt: '2026-08-22'
	},
	{
		id: 'ccna-200-301',
		code: '200-301',
		title: 'Cisco Certified Network Associate (CCNA)',
		vendor: 'Cisco',
		totalQuestions: 160,
		answeredCount: 52,
		lastQuestionIndex: 53,
		updatedAt: '2026-08-19'
	},
	{
		id: 'tf-assoc-003',
		code: 'TA-003',
		title: 'HashiCorp Certified: Terraform Associate',
		vendor: 'HashiCorp',
		totalQuestions: 85,
		answeredCount: 85,
		lastQuestionIndex: null,
		updatedAt: '2026-08-15'
	},
	{
		id: 'rhcsa-ex200',
		code: 'EX200',
		title: 'Red Hat Certified System Administrator (RHCSA)',
		vendor: 'Red Hat',
		totalQuestions: 65,
		answeredCount: 0,
		lastQuestionIndex: null,
		updatedAt: '2026-08-12'
	},
	{
		id: 'pg-admin-17',
		code: 'PG-ADMIN',
		title: 'PostgreSQL Administration & Performance Tuning',
		vendor: 'PostgreSQL',
		totalQuestions: 95,
		answeredCount: 19,
		lastQuestionIndex: 20,
		updatedAt: '2026-08-08'
	}
];

const MOCK_PROGRESS_KEY = 'dump_mock_progress_v1';

interface MockProgressEntry {
	lastQuestionIndex: number | null;
	answers: Record<string, ExamAnswerRecord>;
}

function readProgressStore(): Record<string, MockProgressEntry> {
	if (typeof window === 'undefined') return {};
	try {
		const raw = window.localStorage.getItem(MOCK_PROGRESS_KEY);
		return raw ? (JSON.parse(raw) as Record<string, MockProgressEntry>) : {};
	} catch {
		return {};
	}
}

function writeProgressStore(store: Record<string, MockProgressEntry>): void {
	if (typeof window === 'undefined') return;
	window.localStorage.setItem(MOCK_PROGRESS_KEY, JSON.stringify(store));
}

function mergeExamWithProgress(exam: ExamSummary, entry?: MockProgressEntry): ExamSummary {
	if (!entry) return { ...exam };

	const answeredCount = Object.keys(entry.answers).length;

	return {
		...exam,
		answeredCount,
		lastQuestionIndex: entry.lastQuestionIndex
	};
}

function buildMockQuestions(exam: ExamSummary, topics: ExamTopic[]): ExamQuestion[] {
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
			prompt: isMb330First
				? 'A company uses Dynamics 365 Supply Chain Management. You need to configure warehouse location directives so put-away work selects bulk locations only when pallet quantities are received. Which setup should you configure?'
				: `[${exam.code}] Sample question #${index}: Which configuration best satisfies the operational requirement described for ${exam.title}?`,
			promptVi: isMb330First
				? 'Một công ty sử dụng Dynamics 365 Supply Chain Management. Bạn cần cấu hình chỉ dẫn vị trí kho (location directives) để công việc cất hàng chỉ chọn khu vực bulk khi nhận đủ số lượng theo pallet. Bạn nên cấu hình thiết lập nào?'
				: `[${exam.code}] Câu hỏi mẫu #${index}: Cấu hình nào đáp ứng tốt nhất yêu cầu vận hành cho ${exam.title}?`,
			spec: {
				requiredCount: multipleChoice ? 2 : 1,
				options: labels.map((label) => ({
					id: label.toLowerCase(),
					label,
					text: isMb330First
						? {
								A: 'Configure a location directive line with Restrict by unit set to Pallet.',
								B: 'Enable Allow split on the work template.',
								C: 'Assign a fixed picking location to the item.',
								D: 'Set the warehouse inventory status to Blocked.'
							}[label]
						: `Option ${label} for ${exam.code} question #${index}`,
					textVi: isMb330First
						? {
								A: 'Cấu hình dòng location directive với trường Restrict by unit đặt là Pallet.',
								B: 'Bật tùy chọn Allow split trên work template.',
								C: 'Gán một vị trí lấy hàng cố định cho sản phẩm.',
								D: 'Đặt trạng thái tồn kho của kho thành Blocked.'
							}[label]
						: `Lựa chọn ${label} cho câu #${index} của đề ${exam.code}`
				}))
			},
			answerKey: correctOptionIds,
			maxPoints: correctOptionIds.length,
			explanation: multipleChoice
				? `Options ${correctOptionIds.map((id) => id.toUpperCase()).join(' and ')} are both required for ${exam.code} question #${index}.`
				: `Option ${correctOptionIds[0].toUpperCase()} is correct because it directly enforces the required rule for ${exam.code} question #${index}.`,
			explanationVi: multipleChoice
				? `Cả hai đáp án ${correctOptionIds.map((id) => id.toUpperCase()).join(' và ')} đều cần thiết cho câu #${index} của đề ${exam.code}.`
				: `Đáp án ${correctOptionIds[0].toUpperCase()} đúng vì nó áp dụng trực tiếp quy tắc yêu cầu cho câu #${index} của đề ${exam.code}.`,
			keywords: isMb330First
				? ['Location directives', 'Restrict by unit', 'Pallet', 'Put-away work']
				: [exam.code, topicId.toUpperCase(), `Rule #${index}`],
			keywordsVi: isMb330First
				? ['Chỉ dẫn vị trí kho', 'Giới hạn theo đơn vị', 'Pallet', 'Cất hàng']
				: [exam.code, `Chủ đề ${topicId.toUpperCase()}`, `Quy tắc #${index}`],
			images: []
		};
	});
}

export function mockListExams(params: ExamListParams = {}): Promise<PaginatedExamsResponse> {
	const page = Math.max(1, params.page ?? 1);
	const limit = Math.max(1, params.limit ?? 6);
	const query = (params.q ?? '').trim().toLowerCase();
	const status = params.status ?? 'all';
	const store = readProgressStore();

	const merged = MOCK_EXAMS.map((exam) => mergeExamWithProgress(exam, store[exam.id]));

	const filtered = merged.filter((exam) => {
		if (status !== 'all' && getExamStatus(exam) !== status) return false;
		if (!query) return true;
		return (
			exam.code.toLowerCase().includes(query) ||
			exam.title.toLowerCase().includes(query) ||
			exam.vendor.toLowerCase().includes(query)
		);
	});

	const total = filtered.length;
	const totalPages = Math.max(1, Math.ceil(total / limit));
	const safePage = Math.min(page, totalPages);
	const start = (safePage - 1) * limit;
	const items = filtered.slice(start, start + limit);

	return Promise.resolve({
		items,
		total,
		page: safePage,
		limit,
		totalPages
	});
}

function buildMockTopics(exam: ExamSummary): ExamTopic[] {
	if (exam.id === 'mb-330') {
		return [
			{
				id: 'pim',
				name: 'Implement Product Information Management',
				nameVi: 'Triển khai quản lý thông tin sản phẩm',
				questionCount: 30
			},
			{
				id: 'inv',
				name: 'Implement Inventory Management',
				nameVi: 'Triển khai quản lý tồn kho',
				questionCount: 35
			},
			{
				id: 'scp',
				name: 'Implement Supply Chain Processes',
				nameVi: 'Triển khai quy trình chuỗi cung ứng',
				questionCount: 30
			},
			{
				id: 'wms',
				name: 'Implement Warehouse & Transportation Management',
				nameVi: 'Triển khai quản lý kho và vận chuyển',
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
			name: 'Core Architecture & Configuration',
			nameVi: 'Kiến trúc cốt lõi & cấu hình',
			questionCount: q1
		},
		{
			id: 'ops',
			name: 'Operations, Monitoring & Maintenance',
			nameVi: 'Vận hành, giám sát & bảo trì',
			questionCount: q2
		},
		{
			id: 'sec',
			name: 'Security, Identity & Compliance',
			nameVi: 'Bảo mật, định danh & tuân thủ',
			questionCount: q3
		},
		{
			id: 'adv',
			name: 'Troubleshooting & Best Practices',
			nameVi: 'Xử lý sự cố & phương pháp tối ưu',
			questionCount: q4
		}
	];
}

function buildSeededAnswers(
	exam: ExamSummary,
	questions: ExamQuestion[]
): Record<string, ExamAnswerRecord> {
	const seeded: Record<string, ExamAnswerRecord> = {};
	const count = Math.min(exam.answeredCount, questions.length);
	for (let i = 0; i < count; i++) {
		const q = questions[i];
		const key = Array.isArray(q.answerKey) ? [...q.answerKey] : [];
		seeded[q.id] = {
			questionId: q.id,
			submittedAnswer: key,
			earnedPoints: q.maxPoints,
			maxPoints: q.maxPoints,
			isCorrect: true
		};
	}
	return seeded;
}

export function mockGetExamOverview(examId: string): Promise<ExamDetail> {
	const baseExam = MOCK_EXAMS.find((item) => item.id === examId);
	if (!baseExam) {
		return Promise.reject(new Error(`Exam "${examId}" not found`));
	}

	const store = readProgressStore();
	const entry = store[examId];
	const summary = mergeExamWithProgress(baseExam, entry);
	const rawTopics = buildMockTopics(summary);
	const questions = buildMockQuestions(summary, rawTopics);
	const answers = entry?.answers ?? buildSeededAnswers(baseExam, questions);

	const lastIndex = summary.lastQuestionIndex;
	const continueQuestion =
		lastIndex && lastIndex >= 1 && lastIndex <= questions.length ? questions[lastIndex - 1] : null;

	const topics: ExamTopic[] = rawTopics.map((topic) => {
		const topicQuestions = questions.filter((q) => q.topicId === topic.id);
		const answeredCount = topicQuestions.filter((q) => Boolean(answers[q.id])).length;
		const startQuestionIndex = topicQuestions[0]?.index ?? 1;
		const continueQuestionIndex =
			continueQuestion && continueQuestion.topicId === topic.id ? continueQuestion.index : null;
		return {
			...topic,
			answeredCount,
			startQuestionIndex,
			continueQuestionIndex
		};
	});

	return Promise.resolve({
		...summary,
		answeredCount: Object.keys(answers).length,
		description:
			examId === 'mb-330'
				? 'Practice questions covering product information, inventory control, procurement, sales, and warehouse management in Dynamics 365 Supply Chain Management.'
				: `Comprehensive practice set for ${summary.code} (${summary.title}) organized by exam domains.`,
		descriptionVi:
			examId === 'mb-330'
				? 'Bộ câu hỏi luyện tập về quản lý thông tin sản phẩm, kiểm soát tồn kho, mua hàng, bán hàng và quản lý kho trong Dynamics 365 Supply Chain Management.'
				: `Bộ câu hỏi luyện tập tổng hợp cho ${summary.code} (${summary.title}), phân chia theo các nhóm chủ đề của kỳ thi.`,
		topics,
		questionTypes: (
			['single_choice', 'multiple_choice', 'hotspot', 'drag_drop', 'simulation'] as QuestionType[]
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
						continueQuestion && continueQuestion.questionType === qt
							? continueQuestion.index
							: null
				};
			})
			.filter((x): x is ExamQuestionTypeSummary => x !== null),
		caseStudies: [],
		mockExams: buildMockExamSets(summary, questions, answers, continueQuestion?.index ?? null)
	});
}

function buildMockExamSets(
	summary: ExamSummary,
	questions: ExamQuestion[],
	answers: Record<string, ExamAnswerRecord>,
	lastIndex: number | null
): ExamMockExamSummary[] {
	const chunkSize = 50;
	const sets: ExamMockExamSummary[] = [];
	for (let i = 0; i < questions.length; i += chunkSize) {
		const chunk = questions.slice(i, i + chunkSize);
		const num = sets.length + 1;
		const hasLast = lastIndex !== null && chunk.some((q) => q.index === lastIndex);
		sets.push({
			id: `mock-${num}`,
			title: `${summary.code} Mock Exam ${num}`,
			titleVi: `Đề thi thử ${summary.code} số ${num}`,
			durationMinutes: 100,
			passingScore: 700,
			questionCount: chunk.length,
			answeredCount: chunk.filter((q) => Boolean(answers[q.id])).length,
			startQuestionIndex: chunk[0]?.index ?? 1,
			continueQuestionIndex: hasLast ? lastIndex : null
		});
	}
	return sets;
}

export function mockGetMockExamReport(
	examId: string,
	mockExamId: string
): Promise<MockExamReport> {
	const baseExam = MOCK_EXAMS.find((item) => item.id === examId);
	if (!baseExam) {
		return Promise.reject(new Error(`Exam '${examId}' not found`));
	}

	const store = readProgressStore();
	const entry = store[examId] ?? {};
	const summary = mergeExamWithProgress(baseExam, entry);
	const topics = buildMockTopics(summary);
	const allQuestions = buildMockQuestions(summary, topics);
	const answers = entry.answers ?? {};
	const flags = new Set<string>();

	const match = /^mock-(\d+)$/.exec(mockExamId);
	const num = match ? Number(match[1]) : 1;
	const start = Math.max(0, (num - 1) * 50);
	const chunk = allQuestions.slice(start, start + 50);
	if (chunk.length === 0) {
		return Promise.reject(new Error(`Mock exam '${mockExamId}' not found`));
	}

	const passingScore = 700;
	const durationMinutes = 100;
	const topicLookup = new Map(topics.map((t) => [t.id, t]));
	const topicMap = new Map<string, MockExamTopicReport>();

	let totalMaxPoints = 0;
	let earnedPoints = 0;
	const reportQuestions: MockExamQuestionReportItem[] = chunk.map((q, idx) => {
		const ans = answers[q.id];
		const status: QuestionNavStatus = ans
			? ans.isCorrect
				? 'correct'
				: 'incorrect'
			: 'unanswered';
		const rowEarned = ans ? ans.earnedPoints : 0;
		totalMaxPoints += q.maxPoints;
		earnedPoints += rowEarned;

		const topicMeta = topicLookup.get(q.topicId);
		const existingTopic = topicMap.get(q.topicId) ?? {
			id: q.topicId,
			name: topicMeta?.name ?? q.topicId,
			nameVi: topicMeta?.nameVi,
			questionCount: 0,
			correctCount: 0,
			earnedPoints: 0,
			maxPoints: 0,
			percentage: 0
		};
		existingTopic.questionCount += 1;
		if (status === 'correct') existingTopic.correctCount += 1;
		existingTopic.earnedPoints += rowEarned;
		existingTopic.maxPoints += q.maxPoints;
		topicMap.set(q.topicId, existingTopic);

		return {
			order: idx + 1,
			questionId: q.id,
			questionIndex: q.index,
			topicId: q.topicId,
			topicName: topicMeta?.name ?? q.topicId,
			topicNameVi: topicMeta?.nameVi,
			status,
			earnedPoints: rowEarned,
			maxPoints: q.maxPoints,
			isFlagged: flags.has(q.id)
		};
	});

	const ratio = totalMaxPoints > 0 ? earnedPoints / totalMaxPoints : 0;
	const percentage = Math.round(ratio * 1000) / 10;
	const scaledScore = totalMaxPoints > 0 ? Math.round(ratio * 1000) : 0;
	const passed = totalMaxPoints > 0 && scaledScore >= passingScore;

	let pointsNeededToPass = 0;
	let questionsNeededToPass = 0;
	if (!passed && totalMaxPoints > 0) {
		let minRequiredPoints = totalMaxPoints;
		for (let pts = 0; pts <= totalMaxPoints; pts += 1) {
			if (Math.round((pts / totalMaxPoints) * 1000) >= passingScore) {
				minRequiredPoints = pts;
				break;
			}
		}
		pointsNeededToPass = Math.max(0, minRequiredPoints - earnedPoints);
		const gains = reportQuestions
			.map((q) => Math.max(0, q.maxPoints - q.earnedPoints))
			.filter((g) => g > 0)
			.sort((a, b) => b - a);
		let cumulative = 0;
		for (const gain of gains) {
			if (cumulative >= pointsNeededToPass) break;
			cumulative += gain;
			questionsNeededToPass += 1;
		}
	}

	const topicReports = topics
		.map((t) => topicMap.get(t.id))
		.filter((t): t is MockExamTopicReport => Boolean(t))
		.map((t) => ({
			...t,
			percentage:
				t.maxPoints > 0
					? Math.round((t.earnedPoints / t.maxPoints) * 1000) / 10
					: t.questionCount > 0
						? Math.round((t.correctCount / t.questionCount) * 1000) / 10
						: 0
		}));

	return Promise.resolve({
		examId: summary.id,
		examCode: summary.code,
		examTitle: summary.title,
		mockExamId,
		title: `${summary.code} Mock Exam ${num}`,
		titleVi: `Đề thi thử ${summary.code} số ${num}`,
		durationMinutes,
		passingScore,
		totalQuestions: chunk.length,
		earnedPoints,
		totalMaxPoints,
		percentage,
		scaledScore,
		passed,
		pointsNeededToPass,
		questionsNeededToPass,
		topics: topicReports,
		questions: reportQuestions
	});
}

export function mockGetExamQuestion(
	examId: string,
	options: {
		topicId?: string | null;
		caseStudyId?: string | null;
		questionType?: QuestionType | null;
		mockExamId?: string | null;
		filter?: QuestionFilter | null;
		q?: number | null;
	} = {}
): Promise<ExamQuestionPayload> {
	const baseExam = MOCK_EXAMS.find((item) => item.id === examId);
	if (!baseExam) {
		return Promise.reject(new Error(`Exam "${examId}" not found`));
	}

	const store = readProgressStore();
	const existing = store[examId];
	const summary = mergeExamWithProgress(baseExam, existing);
	const topics = buildMockTopics(summary);
	const allQuestions = buildMockQuestions(summary, topics);
	const answers = existing?.answers ?? buildSeededAnswers(baseExam, allQuestions);

	let mockSlice: ExamQuestion[] | null = null;
	if (options.mockExamId) {
		const match = /^mock-(\d+)$/.exec(options.mockExamId);
		const num = match ? Number(match[1]) : 1;
		const start = Math.max(0, (num - 1) * 50);
		mockSlice = allQuestions.slice(start, start + 50);
	}

	const scopedQuestions = (mockSlice ?? allQuestions).filter((item) => {
		if (options.topicId && item.topicId !== options.topicId) return false;
		if (options.questionType && item.questionType !== options.questionType) return false;
		if (options.caseStudyId === '__any__' && !item.caseStudyId) return false;
		if (options.caseStudyId && options.caseStudyId !== '__any__' && item.caseStudyId !== options.caseStudyId)
			return false;
		return true;
	});

	if (scopedQuestions.length === 0) {
		return Promise.reject(new Error(`No questions found for current filter`));
	}

	let scopePos = 0;
	if (options.q && Number.isInteger(options.q)) {
		const found = scopedQuestions.findIndex((item) => item.index === options.q);
		if (found >= 0) scopePos = found;
	} else if (
		!options.topicId &&
		!options.questionType &&
		!options.caseStudyId &&
		!options.mockExamId &&
		summary.lastQuestionIndex
	) {
		const found = scopedQuestions.findIndex((item) => item.index === summary.lastQuestionIndex);
		if (found >= 0) scopePos = found;
	}

	const question = scopedQuestions[scopePos];
	const currentIndex = question.index;

	// Record the active question as lastQuestionIndex.
	store[examId] = {
		lastQuestionIndex: question.index,
		answers
	};
	writeProgressStore(store);

	const exam: ExamDetail = {
		...summary,
		lastQuestionIndex: question.index,
		description:
			examId === 'mb-330'
				? 'Practice questions covering product information, inventory control, procurement, sales, and warehouse management in Dynamics 365 Supply Chain Management.'
				: `Comprehensive practice set for ${summary.code} (${summary.title}) organized by exam domains.`,
		descriptionVi:
			examId === 'mb-330'
				? 'Bộ câu hỏi luyện tập về quản lý thông tin sản phẩm, kiểm soát tồn kho, mua hàng, bán hàng và quản lý kho trong Dynamics 365 Supply Chain Management.'
				: `Bộ câu hỏi luyện tập tổng hợp cho ${summary.code} (${summary.title}), phân chia theo các nhóm chủ đề của kỳ thi.`,
		topics
	};

	const navItems: QuestionNavItem[] = scopedQuestions.map((item) => {
		const rec = answers[item.id];
		const status: QuestionNavStatus = !rec ? 'unanswered' : rec.isCorrect ? 'correct' : 'incorrect';
		return { index: item.index, status, isFlagged: false };
	});

	return Promise.resolve({
		exam,
		totalInScope: scopedQuestions.length,
		currentIndex,
		question,
		caseStudy: null,
		answer: answers[question.id] ?? null,
		isFlagged: false,
		navItems,
		answeredCount: Object.keys(answers).length,
		flaggedCount: 0
	});
}

export function mockSubmitAnswer(
	examId: string,
	payload: SubmitAnswerRequest
): Promise<ExamAnswerRecord> {
	const baseExam = MOCK_EXAMS.find((item) => item.id === examId);
	if (!baseExam) {
		return Promise.reject(new Error(`Exam "${examId}" not found`));
	}

	const questions = buildMockQuestions(baseExam, buildMockTopics(baseExam));
	const question = questions.find((q) => q.id === payload.questionId);
	if (!question) {
		return Promise.reject(new Error(`Question "${payload.questionId}" not found`));
	}

	const expected = Array.isArray(question.answerKey) ? [...question.answerKey].sort() : [];
	const actual = Array.isArray(payload.submittedAnswer) ? [...payload.submittedAnswer].sort() : [];

	if (question.questionType === 'single_choice' && actual.length !== 1) {
		return Promise.reject(new Error('single-choice question requires exactly one selected option'));
	}
	if (question.questionType === 'multiple_choice') {
		const requiredCount =
			(question.spec as { requiredCount?: number }).requiredCount ?? expected.length;
		if (actual.length !== requiredCount) {
			return Promise.reject(
				new Error(`multiple-choice question requires exactly ${requiredCount} selected options`)
			);
		}
	}

	const isCorrect =
		expected.length === actual.length && expected.every((val, i) => val === actual[i]);
	const earnedPoints = actual.filter((val) => expected.includes(val)).length;

	const record: ExamAnswerRecord = {
		questionId: payload.questionId,
		submittedAnswer: payload.submittedAnswer,
		earnedPoints,
		maxPoints: question.maxPoints,
		isCorrect
	};

	const store = readProgressStore();
	const current = store[examId] ?? {
		lastQuestionIndex: baseExam.lastQuestionIndex,
		answers: buildSeededAnswers(baseExam, questions)
	};
	store[examId] = {
		lastQuestionIndex: payload.questionIndex,
		answers: {
			...current.answers,
			[payload.questionId]: record
		}
	};
	writeProgressStore(store);

	return Promise.resolve(record);
}

export function mockFlagQuestion(
	_examId: string,
	payload: FlagQuestionRequest
): Promise<FlagQuestionResponse> {
	return Promise.resolve({ questionId: payload.questionId, isFlagged: true });
}

export function mockUnflagQuestion(
	_examId: string,
	questionId: string
): Promise<FlagQuestionResponse> {
	return Promise.resolve({ questionId, isFlagged: false });
}

export function mockResetQuestionAnswer(
	examId: string,
	questionId: string
): Promise<ResetQuestionResponse> {
	const store = readProgressStore();
	const entry = store[examId];
	if (entry && entry.answers[questionId]) {
		const nextAnswers = { ...entry.answers };
		delete nextAnswers[questionId];
		store[examId] = { ...entry, answers: nextAnswers };
		writeProgressStore(store);
	}
	return Promise.resolve({ questionId, reset: true });
}

export function mockResetExamProgress(
	examId: string,
	options: {
		topicId?: string | null;
		caseStudyId?: string | null;
		questionType?: QuestionType | null;
		mockExamId?: string | null;
	} = {}
): Promise<ResetExamResponse> {
	const store = readProgressStore();
	const isScoped = Boolean(
		options.topicId || options.caseStudyId || options.questionType || options.mockExamId
	);

	if (!isScoped) {
		store[examId] = { lastQuestionIndex: null, answers: {} };
		writeProgressStore(store);
		return Promise.resolve({ examId, reset: true });
	}

	const baseExam = MOCK_EXAMS.find((item) => item.id === examId);
	const entry = store[examId];
	if (baseExam && entry) {
		const summary = mergeExamWithProgress(baseExam, entry);
		const allQuestions = buildMockQuestions(summary, buildMockTopics(summary));
		let pool = allQuestions;
		if (options.mockExamId) {
			const match = /^mock-(\d+)$/.exec(options.mockExamId);
			const num = match ? Number(match[1]) : 1;
			const start = Math.max(0, (num - 1) * 50);
			pool = allQuestions.slice(start, start + 50);
		}
		const targetIds = new Set(
			pool
				.filter((item) => {
					if (options.topicId && item.topicId !== options.topicId) return false;
					if (options.questionType && item.questionType !== options.questionType) return false;
					if (options.caseStudyId === '__any__' && !item.caseStudyId) return false;
					if (
						options.caseStudyId &&
						options.caseStudyId !== '__any__' &&
						item.caseStudyId !== options.caseStudyId
					) {
						return false;
					}
					return true;
				})
				.map((q) => q.id)
		);
		const nextAnswers = { ...entry.answers };
		for (const qid of targetIds) {
			delete nextAnswers[qid];
		}
		store[examId] = { ...entry, answers: nextAnswers };
		writeProgressStore(store);
	}

	return Promise.resolve({ examId, reset: true });
}

const mockNotesStore = new Map<string, QuestionNote[]>();
let mockNextNoteId = 1;

export function mockListQuestionNotes(
	_examId: string,
	questionId: string
): Promise<QuestionNote[]> {
	return Promise.resolve([...(mockNotesStore.get(questionId) ?? [])]);
}

export function mockCreateQuestionNote(
	_examId: string,
	questionId: string,
	content: string,
	parentId?: number | null
): Promise<QuestionNote> {
	const now = new Date().toISOString().replace(/\.\d{3}Z$/, 'Z');
	const note: QuestionNote = {
		id: mockNextNoteId++,
		questionId,
		parentId: parentId ?? null,
		clientId: 'local-mock-user',
		content: content.trim(),
		createdAt: now,
		updatedAt: now,
		isOwner: true,
		upvotes: 0,
		downvotes: 0,
		score: 0,
		myVote: 0
	};
	mockNotesStore.set(questionId, [note, ...(mockNotesStore.get(questionId) ?? [])]);
	return Promise.resolve(note);
}

export function mockUpdateQuestionNote(
	_examId: string,
	questionId: string,
	noteId: number,
	content: string
): Promise<QuestionNote> {
	const list = mockNotesStore.get(questionId) ?? [];
	const idx = list.findIndex((n) => n.id === noteId);
	if (idx < 0) return Promise.reject(new Error('Note not found'));
	const updated: QuestionNote = {
		...list[idx],
		content: content.trim(),
		updatedAt: new Date().toISOString().replace(/\.\d{3}Z$/, 'Z')
	};
	const next = [...list];
	next[idx] = updated;
	mockNotesStore.set(questionId, next);
	return Promise.resolve(updated);
}

export function mockDeleteQuestionNote(
	_examId: string,
	questionId: string,
	noteId: number
): Promise<DeleteQuestionNoteResponse> {
	const list = mockNotesStore.get(questionId) ?? [];
	mockNotesStore.set(
		questionId,
		list.filter((n) => n.id !== noteId)
	);
	return Promise.resolve({ id: noteId, deleted: true });
}

export function mockVoteQuestionNote(
	_examId: string,
	questionId: string,
	noteId: number,
	vote: -1 | 0 | 1
): Promise<VoteNoteResponse> {
	const list = mockNotesStore.get(questionId) ?? [];
	const idx = list.findIndex((n) => n.id === noteId);
	if (idx < 0) return Promise.reject(new Error('Note not found'));
	const prev = list[idx];
	const nextUp = prev.upvotes - (prev.myVote === 1 ? 1 : 0) + (vote === 1 ? 1 : 0);
	const nextDown = prev.downvotes - (prev.myVote === -1 ? 1 : 0) + (vote === -1 ? 1 : 0);
	const nextScore = nextUp - nextDown;
	const next = [...list];
	next[idx] = { ...prev, upvotes: nextUp, downvotes: nextDown, score: nextScore, myVote: vote };
	mockNotesStore.set(questionId, next);
	return Promise.resolve({
		noteId,
		upvotes: nextUp,
		downvotes: nextDown,
		score: nextScore,
		myVote: vote
	});
}
