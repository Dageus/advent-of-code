package utils

import (
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"runtime"
	"strconv"
	"strings"
)

// puzzle describes the day a caller belongs to, derived from its file path:
// <root>/go/<year>/<NN>/dayNN_test.go -> <root>/inputs/<year>/dayNN.<ext>
type puzzle struct {
	year, day int
	name      string // e.g. "day01"
	inputsDir string // e.g. "<root>/inputs/2025"
}

func (p puzzle) path(ext string) string {
	return filepath.Join(p.inputsDir, p.name+"."+ext)
}

// callerPuzzle resolves the puzzle for the function `skip` frames above it.
func callerPuzzle(skip int) puzzle {
	_, filename, _, ok := runtime.Caller(skip + 1)
	if !ok {
		panic("could not recover caller information")
	}

	name := strings.TrimSuffix(filepath.Base(filename), ".go")
	name = strings.TrimSuffix(name, "_test")

	dayDir := filepath.Dir(filename)
	yearDir := filepath.Dir(dayDir)
	root := filepath.Dir(filepath.Dir(yearDir))

	year, err := strconv.Atoi(filepath.Base(yearDir))
	if err != nil {
		panic(fmt.Errorf("expected a year directory above %s: %w", filename, err))
	}
	day, err := strconv.Atoi(filepath.Base(dayDir))
	if err != nil {
		panic(fmt.Errorf("expected a day directory for %s: %w", filename, err))
	}

	return puzzle{
		year:      year,
		day:       day,
		name:      name,
		inputsDir: filepath.Join(root, "inputs", filepath.Base(yearDir)),
	}
}

// Input returns the input filename based on the calling file's name.
// e.g., if called from "go/2025/01/day01_test.go", it returns
// "inputs/2025/day01.input", downloading it first if it doesn't exist.
func Input() string {
	p := callerPuzzle(1)
	inputPath := p.path("input")

	if _, err := os.Stat(inputPath); os.IsNotExist(err) {
		fmt.Printf("%s doesn't exist, downloading %d day %d\n", inputPath, p.year, p.day)

		b, err := DownloadInput(p.year, p.day)
		if err != nil {
			panic(err)
		}
		if err := os.MkdirAll(p.inputsDir, 0o755); err != nil {
			panic(err)
		}
		if err := os.WriteFile(inputPath, b, 0o644); err != nil {
			panic(err)
		}
	}
	return inputPath
}

// Sample returns the sample filename based on the calling file's name.
// e.g., if called from "go/2025/01/day01_test.go", it returns
// "inputs/2025/day01.sample".
func Sample() string {
	samplePath := callerPuzzle(1).path("sample")

	if _, err := os.Stat(samplePath); os.IsNotExist(err) {
		panic(fmt.Errorf("sample input doesn't exist, please create and populate %v with the sample", samplePath))
	}
	return samplePath
}

// DownloadInput fetches a puzzle input from adventofcode.com. It needs your
// session cookie in the AOC_SESSION environment variable (copy the value of
// the "session" cookie from your browser while logged in).
func DownloadInput(year, day int) ([]byte, error) {
	session := strings.TrimSpace(os.Getenv("AOC_SESSION"))
	if session == "" {
		return nil, fmt.Errorf("AOC_SESSION is not set, can't download %d day %d", year, day)
	}

	url := fmt.Sprintf("https://adventofcode.com/%d/day/%d/input", year, day)
	req, err := http.NewRequest(http.MethodGet, url, nil)
	if err != nil {
		return nil, err
	}
	req.AddCookie(&http.Cookie{Name: "session", Value: session})
	// Advent of Code asks automated tools to identify themselves.
	req.Header.Set("User-Agent", "github.com/Dageus/advent-of-code/go")

	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		return nil, err
	}
	defer resp.Body.Close()

	body, err := io.ReadAll(resp.Body)
	if err != nil {
		return nil, err
	}
	if resp.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("downloading %s: %s: %s", url, resp.Status, strings.TrimSpace(string(body)))
	}
	return body, nil
}
