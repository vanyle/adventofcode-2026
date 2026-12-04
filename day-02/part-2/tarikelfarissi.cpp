#pragma GCC target("avx2,bmi,bmi2,popcnt,lzcnt")

#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>

std::string Run(const std::string& input) {
  std::array<int, 24> nbSteps {};
  for (const char& currentChar : input) {
    nbSteps[currentChar - 'b'] ++;
  }
  int nbJumps = nbSteps[16] * 6; // r
  int changingSteps = 5;
  for (int i : {20, 0, 5, 23, 13}) {
    if (nbSteps[i] > 0) {
      nbJumps += changingSteps + 6 * (nbSteps[i] - 1);
      changingSteps = 5;
    }
    else {
      changingSteps --;
    }
  }
  return std::to_string(nbJumps);
}

int main(int argc, char* argv[]) {
  if (argc < 2) {
    std::cout << "Missing one argument" << std::endl;
    exit(1);
  }
  auto args = std::span(argv, static_cast<size_t>(argc));

  auto start = std::chrono::high_resolution_clock::now();
  auto answer = Run(args[1]);
  auto end = std::chrono::high_resolution_clock::now();

  std::cout << "_duration:"
            << std::chrono::duration<float, std::milli>(end - start).count()
            << "\n";

  std::cout << answer << "\n";
  return 0;
}
