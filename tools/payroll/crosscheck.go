// Synthetic cross-check of Figtree's Singapore payroll against the SG Payroll
// Go packages. Every input here is made up; nothing personal is involved.
package main

import (
	"encoding/json"
	"os"

	"github.com/jameschia26-design/sg-payroll/backend/internal/statutory"
)

type cpfCase struct {
	Name   string  `json:"name"`
	Wages  float64 `json:"wages"`
	Dob    string  `json:"dob"`
	Status string  `json:"status"`
	Month  string  `json:"month"`
	AW     float64 `json:"aw"`
	EmployeeCpf float64 `json:"employee_cpf"`
	EmployerCpf float64 `json:"employer_cpf"`
	TotalCpf    float64 `json:"total_cpf"`
	Subject     float64 `json:"subject"`
	AwSubject   float64 `json:"aw_subject"`
	AwAllocated float64 `json:"aw_allocated"`
}

type sdlCase struct {
	Gross float64 `json:"gross"`
	Month string  `json:"month"`
	Levy  float64 `json:"levy"`
}

type shgCase struct {
	Wages  float64 `json:"wages"`
	Race   string  `json:"race"`
	Religion string `json:"religion"`
	Status string  `json:"status"`
	Override string `json:"override"`
	Type string   `json:"type"`
	Deduction float64 `json:"deduction"`
}

func main() {
	cpfInputs := []cpfCase{
		{Name: "young citizen 3000", Wages: 3000, Dob: "1990-05-10", Status: "Citizen", Month: "2026-01"},
		{Name: "young citizen 6000 above ceiling", Wages: 6000, Dob: "1990-05-10", Status: "Citizen", Month: "2026-01"},
		{Name: "older citizen 3000", Wages: 3000, Dob: "1960-02-02", Status: "Citizen", Month: "2026-01"},
		{Name: "young citizen 1000 and bonus 500 in December", Wages: 1000, Dob: "1995-11-11", Status: "Citizen", Month: "2026-12", AW: 500},
		{Name: "PR year one 2500", Wages: 2500, Dob: "1992-07-07", Status: "PR_Yr1", Month: "2026-01"},
		{Name: "PR year two 2500", Wages: 2500, Dob: "1992-07-07", Status: "PR_Yr2", Month: "2026-01"},
		{Name: "PR year three 2500", Wages: 2500, Dob: "1992-07-07", Status: "PR_Yr3Plus", Month: "2026-01"},
		{Name: "work permit 2000 is exempt", Wages: 2000, Dob: "1988-01-01", Status: "WP", Month: "2026-01"},
	}
	for i := range cpfInputs {
		in := statutory.CpfInput{
			Wages:             cpfInputs[i].Wages,
			Dob:               cpfInputs[i].Dob,
			CitizenshipStatus: cpfInputs[i].Status,
			PeriodMonth:       cpfInputs[i].Month,
			AdditionalWages:   cpfInputs[i].AW,
			AwMonthsRemaining: 1,
		}
		out := statutory.CalculateCPF(in)
		cpfInputs[i].EmployeeCpf = out.EmployeeCpf
		cpfInputs[i].EmployerCpf = out.EmployerCpf
		cpfInputs[i].TotalCpf = out.TotalCpf
		cpfInputs[i].Subject = out.SubjectWages
		cpfInputs[i].AwSubject = out.AwSubject
		cpfInputs[i].AwAllocated = out.AwAllocated
	}

	sdlInputs := []sdlCase{
		{Gross: 0, Month: "2026-01"},
		{Gross: 800, Month: "2026-01"},
		{Gross: 2000, Month: "2026-01"},
		{Gross: 4500, Month: "2026-01"},
		{Gross: 9000, Month: "2026-01"},
		{Gross: 20000, Month: "2026-01"},
	}
	for i := range sdlInputs {
		sdlInputs[i].Levy = statutory.CalculateSDL(sdlInputs[i].Gross, sdlInputs[i].Month)
	}

	shgInputs := []shgCase{
		{Wages: 2500, Race: "chinese", Religion: "buddhist", Status: "Citizen"},
		{Wages: 800, Race: "chinese", Religion: "buddhist", Status: "Citizen"},
		{Wages: 2500, Race: "indian", Religion: "hindu", Status: "Citizen"},
		{Wages: 2500, Race: "malay", Religion: "muslim", Status: "Citizen"},
		{Wages: 2500, Race: "eurasian", Religion: "christian", Status: "Citizen"},
		{Wages: 2500, Race: "chinese", Religion: "buddhist", Status: "PR_Yr2"},
		{Wages: 2500, Race: "chinese", Religion: "buddhist", Status: "Citizen", Override: "None"},
	}
	for i := range shgInputs {
		out := statutory.CalculateSHG(statutory.SHGInput{
			Wages:             shgInputs[i].Wages,
			Race:              shgInputs[i].Race,
			Religion:          shgInputs[i].Religion,
			CitizenshipStatus: shgInputs[i].Status,
			ShgOverride:       shgInputs[i].Override,
		})
		shgInputs[i].Type = string(out.Type)
		shgInputs[i].Deduction = out.Deduction
	}

	doc := map[string]any{"cpf": cpfInputs, "sdl": sdlInputs, "shg": shgInputs}
	enc := json.NewEncoder(os.Stdout)
	enc.SetIndent("", " ")
	_ = enc.Encode(doc)
}
