import type { ExamSummary, LocalizedText } from '#lib/types/exam';

export const MOCK_EXAMS: readonly ExamSummary[] = [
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

export const getMockExamDescription = (examId: string, summary: ExamSummary): LocalizedText => ({
	en:
		examId === 'mb-330'
			? 'Practice questions covering product information, inventory control, procurement, sales, and warehouse management in Dynamics 365 Supply Chain Management.'
			: `Comprehensive practice set for ${summary.code} (${summary.title}) organized by exam domains.`,
	vi:
		examId === 'mb-330'
			? 'Bộ câu hỏi luyện tập về quản lý thông tin sản phẩm, kiểm soát tồn kho, mua hàng, bán hàng và quản lý kho trong Dynamics 365 Supply Chain Management.'
			: `Bộ câu hỏi luyện tập tổng hợp cho ${summary.code} (${summary.title}), phân chia theo các nhóm chủ đề của kỳ thi.`
});
